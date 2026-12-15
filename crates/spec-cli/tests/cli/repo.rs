use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

pub const CONFIG: &str = r#"domains = [{ prefix = "AUTH", folder = "shop/auth" }]
code_roots = [{ path = ".", language = "rust" }]
"#;

pub const LOGIN: &str = "\
# Login

## AUTH-003 After 5 failed attempts, the account MUST be locked.
- Status: implemented
- Verification: test

### Scenario: Lockout active
- WHEN the account is locked
- THEN the correct password is rejected as well
";

/// An index file, which every folder below `specs/` needs.
pub const INDEX: &str = "# Folder\n\nWhat the folder is about.\n";

/// A repository in a fresh folder below Cargo's temporary directory.
pub struct Repo {
    root: PathBuf,
}

pub struct Run {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Repo {
    pub fn new(name: &str) -> Repo {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("cli")
            .join(name);
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        Repo { root }
    }

    /// A repository with `CONFIG` and the login spec file.
    pub fn with_login(name: &str, login: &str) -> Repo {
        let repo = Repo::new(name);
        repo.write("specs/config.toml", CONFIG);
        for folder in ["specs", "specs/shop", "specs/shop/auth"] {
            repo.write(&format!("{folder}/index.md"), INDEX);
        }
        repo.write("specs/shop/auth/login.md", login);
        repo
    }

    pub fn write(&self, path: &str, content: &str) -> &Repo {
        let path = self.root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
        self
    }

    pub fn spec(&self, args: &[&str]) -> Run {
        let output: Output = Command::new(env!("CARGO_BIN_EXE_spec"))
            .args(args)
            .current_dir(&self.root)
            .output()
            .unwrap();
        Run {
            code: output.status.code().unwrap(),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }
}
