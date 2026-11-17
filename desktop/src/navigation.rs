//! Keep a new desktop release clear of pages cached by an older server.

use tauri::Url;

pub fn practice_url(port: u16, version: &str) -> Url {
    // Old releases allowed the unversioned entry page to stay fresh without contacting the server.
    let mut url = Url::parse(&format!("http://127.0.0.1:{port}/"))
        .expect("a loopback address with a u16 port is a valid URL");
    url.query_pairs_mut().append_pair("v", version);
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn releases_bypass_old_entry_pages_without_changing_the_storage_origin() {
        let old = practice_url(17988, "0.1.7");
        let new = practice_url(17988, "0.1.8");
        assert_ne!(old, new);
        assert_ne!(new.as_str(), "http://127.0.0.1:17988/");
        assert_eq!(new.origin().ascii_serialization(), "http://127.0.0.1:17988");
        assert_eq!(new.path(), "/");
        assert_eq!(
            new.query_pairs().collect::<Vec<_>>(),
            [("v".into(), "0.1.8".into())]
        );
        assert_eq!(new, practice_url(17988, "0.1.8"));
    }

    #[test]
    fn version_metadata_is_one_encoded_query_value() {
        let version = "0.1.8+cache.fix";
        let url = practice_url(17988, version);
        assert_eq!(
            url.query_pairs().collect::<Vec<_>>(),
            [("v".into(), version.into())]
        );
        assert!(url.fragment().is_none());
    }
}
