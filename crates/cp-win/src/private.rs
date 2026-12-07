pub const BROWSERS: [&str; 2] = ["chrome", "msedge"];

pub const SOURCE: &str = "Chromium internal source URL";

pub const LEFT_OUT: [&str; 2] = [SOURCE, "Chromium internal source RFH token"];

pub fn browsed(owner: Option<&str>, source: Option<&[u8]>) -> bool {
    owner.is_some_and(is_a_browser) && source.is_some_and(from_a_page)
}

pub fn is_a_browser(owner: &str) -> bool {
    BROWSERS.iter().any(|one| owner.eq_ignore_ascii_case(one))
}

pub fn from_a_page(source: &[u8]) -> bool {
    let end = source
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(source.len());
    let Ok(said) = std::str::from_utf8(&source[..end]) else {
        return false;
    };
    if said.is_empty()
        || said
            .chars()
            .any(|one| one.is_whitespace() || one.is_control())
    {
        return false;
    }
    let Some(rest) = after_scheme(said) else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority.rsplit('@').next().unwrap_or_default();
    let host = host
        .rsplit_once(':')
        .filter(|(_, port)| port.chars().all(|one| one.is_ascii_digit()))
        .map_or(host, |(name, _)| name);
    !host.is_empty() && !host.starts_with('.')
}

fn after_scheme(said: &str) -> Option<&str> {
    ["https://", "http://"].iter().find_map(|scheme| {
        said.get(..scheme.len())
            .filter(|head| head.eq_ignore_ascii_case(scheme))
            .map(|_| &said[scheme.len()..])
    })
}

#[cfg(test)]
#[path = "private_test.rs"]
mod tests;
