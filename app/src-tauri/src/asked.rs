use std::sync::Mutex;
use tauri::async_runtime::{Receiver, Sender, channel};

#[derive(Default)]
pub struct Asked(Mutex<Book>);

#[derive(Default)]
struct Book {
    last: u64,
    waiting: Vec<Waiting>,
}

struct Waiting {
    number: u64,
    whose: u32,
    told: Sender<bool>,
}

impl Asked {
    pub fn wait(&self, whose: u32) -> Option<(u64, Receiver<bool>)> {
        let mut book = self.0.lock().ok()?;
        book.last += 1;
        let number = book.last;
        let (told, answer) = channel(1);
        book.waiting.push(Waiting {
            number,
            whose,
            told,
        });
        Some((number, answer))
    }

    pub fn answer(&self, number: u64, done: bool) {
        if let Ok(mut book) = self.0.lock()
            && let Some(at) = book.waiting.iter().position(|one| one.number == number)
        {
            let _ = book.waiting.swap_remove(at).told.try_send(done);
        }
    }

    pub fn nobody_answers(&self, whose: u32) {
        if let Ok(mut book) = self.0.lock() {
            book.waiting.retain(|one| one.whose != whose);
        }
    }
}

pub async fn heard(mut answer: Receiver<bool>) -> Result<(), String> {
    match answer.recv().await {
        Some(true) => Ok(()),
        Some(false) => Err("the panel could not empty the history".to_owned()),
        None => Err("the panel closed before it answered".to_owned()),
    }
}

#[cfg(test)]
#[path = "asked_test.rs"]
mod tests;
