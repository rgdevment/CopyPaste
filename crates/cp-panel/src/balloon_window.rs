use super::{Birth, Inner, QUIET, Whereabouts, birth, told};
use crate::{Bubble, Panel};
use slint::ComponentHandle;
use std::rc::Rc;

pub(super) fn whereabouts(window: &slint::Window) -> Whereabouts {
    use i_slint_backend_winit::WinitWindowAccessor;
    use std::future::Future;
    use std::task::{Context, Poll, Waker};
    let mut asked = std::pin::pin!(window.winit_window());
    match asked.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(Ok(_)) => Whereabouts::There,
        Poll::Ready(Err(_)) => Whereabouts::Elsewhere,
        Poll::Pending => Whereabouts::Coming,
    }
}

impl Inner {
    pub(super) fn made(self: &Rc<Self>, ui: &Panel) -> Option<&Bubble> {
        let bubble = self.window()?;
        let window = whereabouts(bubble.window());
        match birth(self.born.get(), window, crate::here::BUBBLE_DRESSED_FIRST) {
            Birth::Ready => Some(bubble),
            Birth::Open => self.open(ui, bubble).then_some(bubble),
            Birth::Dress => self.dress(Some(ui), bubble).then_some(bubble),
            Birth::Wait if self.wait(ui, bubble) => None,
            Birth::Wait => self.open(ui, bubble).then_some(bubble),
        }
    }

    fn open(&self, ui: &Panel, bubble: &Bubble) -> bool {
        bubble
            .window()
            .set_position(slint::PhysicalPosition::new(-32_000, -32_000));
        if !opened(bubble) {
            return false;
        }
        if let Some(handle) = crate::app::handle_of(bubble.window()) {
            crate::here::bubble_born(handle, bubble.get_corner());
        }
        if crate::here::BUBBLE_TAKES_KEYS && ui.window().is_visible() {
            crate::app::forward(ui);
        }
        true
    }

    fn dress(&self, ui: Option<&Panel>, bubble: &Bubble) -> bool {
        let Some(handle) = crate::app::handle_of(bubble.window()) else {
            return false;
        };
        crate::here::bubble_born(handle, bubble.get_corner());
        bubble
            .window()
            .set_position(slint::PhysicalPosition::new(-32_000, -32_000));
        if !opened(bubble) {
            return false;
        }
        self.born.set(true);
        if !self.drawn.get() {
            crate::here::bubble_ordered(handle, None, false);
            told(match crate::here::bubble_on_screen(handle) {
                Some(false) => "the bubble was dressed and waits off screen",
                Some(true) => "the bubble was dressed but is still on screen",
                None => "the bubble was dressed where it cannot be seen to",
            });
        }
        if crate::here::BUBBLE_TAKES_KEYS
            && let Some(ui) = ui.filter(|ui| ui.window().is_visible())
        {
            crate::app::forward(ui);
        }
        true
    }

    fn wait(self: &Rc<Self>, ui: &Panel, bubble: &Bubble) -> bool {
        use i_slint_backend_winit::WinitWindowAccessor;
        if self.waiting.replace(true) {
            return true;
        }
        let (inner, own, panel) = (Rc::downgrade(self), bubble.as_weak(), ui.as_weak());
        let spawned = slint::spawn_local(async move {
            let Some(bubble) = own.upgrade() else {
                return;
            };
            let there = bubble.window().winit_window().await.is_ok();
            let Some(inner) = inner.upgrade() else {
                return;
            };
            inner.waiting.set(false);
            let ui = panel.upgrade();
            if there
                && !inner.born.get()
                && inner.dress(ui.as_ref(), &bubble)
                && let Some(ui) = ui.filter(|ui| ui.window().is_visible())
            {
                ui.invoke_settled();
            }
        });
        match spawned {
            Ok(_) => true,
            Err(why) => {
                self.waiting.set(false);
                crate::note::note(&format!(
                    "the bubble could not wait for its window, so it opens at once: {why}"
                ));
                false
            }
        }
    }
}

fn opened(bubble: &Bubble) -> bool {
    QUIET.with(|quiet| quiet.set(true));
    let opened = bubble.show();
    QUIET.with(|quiet| quiet.set(false));
    if let Err(why) = opened {
        crate::note::note(&format!("the bubble could not be shown: {why}"));
        return false;
    }
    true
}
