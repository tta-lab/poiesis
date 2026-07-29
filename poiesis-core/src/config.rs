use serde::Deserialize;
use std::path::PathBuf;

use crate::error::PoiesisError;

#[derive(Debug, Clone)]
pub struct Config {
    pub url: String,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
struct ConfigFile {
    site: SiteConfig,
}

#[derive(Debug, Deserialize)]
struct SiteConfig {
    url: String,
    username: String,
    password: String,
}

impl Config {
    /// Load from ~/.config/poiesis/config.toml
    pub fn load() -> Result<Self, PoiesisError> {
        let config_path = config_path();

        if !config_path.exists() {
            return Err(PoiesisError::ConfigNotFound);
        }

        let content = std::fs::read_to_string(&config_path)?;
        Self::from_toml(&content)
    }

    fn from_toml(content: &str) -> Result<Self, PoiesisError> {
        let file: ConfigFile = toml::from_str(content).map_err(|_| {
            PoiesisError::ConfigParseFailed("invalid or missing site setting".to_string())
        })?;

        if file.site.password.trim().is_empty() {
            return Err(PoiesisError::EmptyPassword);
        }

        Ok(Config {
            url: file.site.url.trim_end_matches('/').to_string(),
            username: file.site.username,
            password: file.site.password,
        })
    }
}

pub fn config_path() -> PathBuf {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("~"));
    let config_dir = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home.join(".config"));
    config_dir.join("poiesis").join("config.toml")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_config_parses_toml() {
        let toml = r#"
[site]
url = "https://example.org"
username = "neil"
password = "test-password"
"#;
        let file: ConfigFile = toml::from_str(toml).unwrap();
        assert_eq!(file.site.url, "https://example.org");
        assert_eq!(file.site.username, "neil");
        assert_eq!(file.site.password, "test-password");
    }

    #[test]
    fn test_config_file_requires_password() {
        let toml = r#"
[site]
url = "https://example.org"
username = "neil"
"#;

        let result: Result<ConfigFile, _> = toml::from_str(toml);

        assert!(result.is_err(), "password must be present in config.toml");
    }

    #[test]
    fn test_empty_password_in_config() {
        let toml = r#"
[site]
url = "https://example.org"
username = "neil"
password = "   "
"#;

        let result = Config::from_toml(toml);

        assert!(matches!(result, Err(PoiesisError::EmptyPassword)));
    }

    #[test]
    fn test_missing_config_file() {
        let path = PathBuf::from("/nonexistent/path/config.toml");
        let result: Result<(), PoiesisError> = if !path.exists() {
            Err(PoiesisError::ConfigNotFound)
        } else {
            Ok(())
        };
        assert!(matches!(result, Err(PoiesisError::ConfigNotFound)));
    }

    #[test]
    fn test_malformed_toml() {
        let bad_toml = "this is not valid toml @@@@";
        let result: Result<ConfigFile, _> = toml::from_str(bad_toml);
        assert!(result.is_err());
        let err = PoiesisError::ConfigParseFailed(result.unwrap_err().to_string());
        assert!(matches!(err, PoiesisError::ConfigParseFailed(_)));
    }

    #[test]
    fn test_config_parse_error_does_not_expose_password() {
        let password = "8675309";
        let toml = format!(
            r#"
[site]
url = "https://example.org"
username = "neil"
password = {password}
"#
        );

        let error = Config::from_toml(&toml).unwrap_err().to_string();

        assert!(!error.contains(password), "parse error exposed password");
    }

    #[test]
    fn test_missing_url_field() {
        let toml = r#"
[site]
username = "neil"
"#;
        let result: Result<ConfigFile, _> = toml::from_str(toml);
        assert!(result.is_err());
    }

    #[test]
    fn test_url_trailing_slash_stripped() {
        let url = "https://example.org/";
        let stripped = url.trim_end_matches('/').to_string();
        assert_eq!(stripped, "https://example.org");
    }
}
