use anyhow::{Context, bail, ensure};

const DEFAULT_SERVER: &str = "http://127.0.0.1:8080";

#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    pub server: String,
    pub user: Option<String>,
    pub profile: String,
    pub ephemeral: bool,
}

impl Options {
    pub fn from_env() -> anyhow::Result<Self> {
        let server = std::env::var("HOUSEHOLD_SERVER").unwrap_or_else(|_| DEFAULT_SERVER.into());
        Self::parse(server, std::env::args().skip(1))
    }

    fn parse(server: String, args: impl IntoIterator<Item = String>) -> anyhow::Result<Self> {
        let mut options = Self {
            server,
            user: None,
            profile: "default".into(),
            ephemeral: false,
        };
        let mut args = args.into_iter();
        while let Some(flag) = args.next() {
            let mut value = || args.next().with_context(|| format!("{flag} needs a value"));
            match flag.as_str() {
                "--server" => options.server = value()?,
                "--user" => options.user = Some(value()?),
                "--profile" => options.profile = value()?,
                "--ephemeral" => options.ephemeral = true,
                _ => bail!("unknown option {flag}"),
            }
        }
        // The profile names a file.
        ensure!(
            !options.profile.is_empty()
                && options
                    .profile
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'),
            "a profile name may hold only letters, digits, '-' and '_'"
        );
        Ok(options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> anyhow::Result<Options> {
        Options::parse("s".into(), args.iter().map(|a| (*a).to_owned()))
    }

    #[test]
    fn reads_flags() {
        let options = parse(&["--user", "ada", "--ephemeral", "--server", "http://x"]).unwrap();
        assert_eq!(options.user.as_deref(), Some("ada"));
        assert_eq!(options.server, "http://x");
        assert!(options.ephemeral);
    }

    #[test]
    fn rejects_bad_input() {
        assert!(parse(&["--user"]).is_err());
        assert!(parse(&["--nope"]).is_err());
        assert!(parse(&["--profile", "../x"]).is_err());
    }
}
