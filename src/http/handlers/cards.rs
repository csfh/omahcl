use laravel::prelude::*;

/// A card key is 16 lowercase hex characters, optionally followed by `.png`.
pub fn parse_key(segment: &str) -> Option<(&str, bool)> {
    let (key, png) = match segment.strip_suffix(".png") {
        Some(key) => (key, true),
        None => (segment, false),
    };
    let hex = key.len() == 16 && key.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    hex.then_some((key, png))
}

pub async fn show(Params(segment): Params<String>) -> Response {
    let Some((key, png)) = parse_key(&segment) else {
        return laravel::abort(404).into_response();
    };
    if png {
        format!("png {key}")
            .with_header("content-type", "image/png")
            .into_response()
    } else {
        format!("card {key}").into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::parse_key;

    #[test]
    fn parses_page_and_png_keys() {
        assert_eq!(parse_key("0123456789abcdef"), Some(("0123456789abcdef", false)));
        assert_eq!(parse_key("0123456789abcdef.png"), Some(("0123456789abcdef", true)));
        assert_eq!(parse_key("0123456789ABCDEF"), None);
        assert_eq!(parse_key("0123456789abcde"), None);
        assert_eq!(parse_key("0123456789abcdef.gif"), None);
    }
}
