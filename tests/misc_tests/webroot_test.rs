use relay_web_server::webroot::webroothandler::{resolve_file_path, serve_file};
use std::path::Path;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_file() {
        let result = serve_file("static_files/main.html");

        assert!(result.is_ok());
        assert!(!result.unwrap().is_empty());

        let result = serve_file("static_files/404.html");

        assert!(result.is_ok());
        assert!(!result.unwrap().is_empty());
    }

    #[test]
    fn get_file_with_leading_slash() {
        let result = serve_file("/static_files/main.html");

        assert!(result.is_ok());
        assert!(!result.unwrap().is_empty());
    }

    #[test]
    fn get_non_exting_file() {
        let result = serve_file("static_files/wrong.html");

        assert!(result.is_err());

        let result = serve_file(" ");

        assert!(result.is_err());

        let result = serve_file("   ");

        assert!(result.is_err());
    }

    #[test]
    fn get_empty_file_path() {
        let result = serve_file("");

        assert!(result.is_err());
    }

    #[test]
    fn reject_parent_directory_traversal() {
        for path in [
            "../main.html",
            "/../main.html",
            "images/../../main.html",
            "..",
        ] {
            assert!(serve_file(path).is_err(), "expected error for {path}");
        }
    }

    #[test]
    fn reject_encoded_parent_directory_traversal() {
        for path in ["%2e%2e/main.html", "..%2Fmain.html", "%2e%2e%2fmain.html"] {
            assert!(serve_file(path).is_err(), "expected error for {path}");
        }
    }

    #[test]
    fn reject_platform_absolute_or_unc_path() {
        for path in [
            "C:/Windows/win.ini",
            "C:\\Windows\\win.ini",
            "\\\\server\\share\\main.html",
            "//server/share/main.html",
        ] {
            assert!(serve_file(path).is_err(), "expected error for {path}");
        }
    }

    #[test]
    fn reject_directory_path() {
        for path in [".", "./", "/"] {
            assert!(serve_file(path).is_err(), "expected error for {path}");
        }
    }

    #[test]
    fn leading_slash_is_relative_to_webroot() {
        assert!(serve_file("/static_files/404.html").is_ok());
        assert!(serve_file("/etc/passwd").is_err());
    }

    #[test]
    fn resolve_file_path_returns_canonical_path_inside_webroot() {
        let webroot = std::fs::canonicalize(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("src")
                .join("webroot"),
        )
        .unwrap();

        let path = resolve_file_path("static_files/main.html").unwrap();

        assert!(path.is_absolute());
        assert!(path.starts_with(&webroot));
        assert!(path.ends_with("main.html"));
        assert_eq!(
            path,
            std::fs::canonicalize(webroot.join("static_files/main.html")).unwrap()
        );
    }

    #[test]
    fn resolve_file_path_accepts_leading_slash() {
        assert_eq!(
            resolve_file_path("/static_files/404.html").unwrap(),
            resolve_file_path("static_files/404.html").unwrap()
        );
    }

    #[test]
    fn resolve_file_path_rejects_invalid_uris() {
        for uri in ["", "../main.html", "%2e%2e/main.html", "C:/Windows/win.ini"] {
            assert!(
                resolve_file_path(uri).is_err(),
                "expected error for {uri}"
            );
        }
    }

    #[test]
    fn resolve_file_path_missing_file_is_error() {
        assert!(resolve_file_path("static_files/nope.xyz").is_err());
    }
}
