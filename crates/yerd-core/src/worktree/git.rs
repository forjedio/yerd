//! Reading `git worktree list` output and `git worktree add` arguments.

use std::path::{Component, Path, PathBuf};

use crate::error::{CoreError, WorktreeErrorReason};

/// The lock reason git sets while `git worktree add` is checking out.
const INITIALIZING: &str = "initializing";

/// One entry of `git worktree list --porcelain -z`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GitWorktree {
    /// The worktree's folder.
    pub path: PathBuf,
    /// The checked-out commit. `None` for a bare repository.
    pub head: Option<String>,
    /// The checked-out branch without `refs/heads/`. `None` when detached or
    /// bare.
    pub branch: Option<String>,
    /// Whether this is a bare repository rather than a checkout.
    pub bare: bool,
    /// The lock reason when locked, empty when none was given.
    pub locked: Option<String>,
}

impl GitWorktree {
    /// Whether git is still checking this worktree out, or was killed while
    /// doing so.
    #[must_use]
    pub fn is_initializing(&self) -> bool {
        self.locked.as_deref() == Some(INITIALIZING)
    }
}

/// Parses `git worktree list --porcelain -z`. The first entry is the main
/// checkout. Attributes this version of Yerd does not know are ignored.
///
/// # Errors
///
/// Returns [`CoreError::InvalidWorktree`] when there is no entry, or an entry
/// does not start with its path.
pub fn parse_worktree_list(output: &str) -> Result<Vec<GitWorktree>, CoreError> {
    let worktrees = output
        .split("\0\0")
        .map(|record| record.trim_matches('\0'))
        .filter(|record| !record.is_empty())
        .map(parse_record)
        .collect::<Result<Vec<_>, _>>()?;
    if worktrees.is_empty() {
        return Err(unreadable(output));
    }
    Ok(worktrees)
}

fn parse_record(record: &str) -> Result<GitWorktree, CoreError> {
    let mut lines = record.split('\0');
    let path = lines
        .next()
        .and_then(|line| line.strip_prefix("worktree "))
        .filter(|path| !path.is_empty())
        .ok_or_else(|| unreadable(record))?;
    let mut worktree = GitWorktree {
        path: PathBuf::from(path),
        ..GitWorktree::default()
    };
    for line in lines {
        let (key, value) = line.split_once(' ').unwrap_or((line, ""));
        match key {
            "HEAD" => worktree.head = Some(value.to_owned()),
            "branch" => {
                let name = value.strip_prefix("refs/heads/").unwrap_or(value);
                worktree.branch = Some(name.to_owned());
            }
            "bare" => worktree.bare = true,
            "locked" => worktree.locked = Some(value.to_owned()),
            _ => {}
        }
    }
    Ok(worktree)
}

fn unreadable(input: &str) -> CoreError {
    CoreError::InvalidWorktree {
        input: input.replace('\0', "\n"),
        reason: WorktreeErrorReason::UnreadableList,
    }
}

/// The entries of `after` whose path is not in `before`.
#[must_use]
pub fn new_worktrees<'a>(before: &[GitWorktree], after: &'a [GitWorktree]) -> Vec<&'a GitWorktree> {
    after
        .iter()
        .filter(|entry| !before.iter().any(|old| old.path == entry.path))
        .collect()
}

/// `path` with `.` and `..` resolved by name alone, so it also works for a path
/// that no longer exists. A `..` at the root stays there.
#[must_use]
pub fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => match out.components().next_back() {
                Some(Component::Normal(_)) => {
                    out.pop();
                }
                Some(Component::RootDir | Component::Prefix(_)) => {}
                _ => out.push(part),
            },
            _ => out.push(part),
        }
    }
    out
}

/// What one `git worktree add` argument is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Argument {
    Option,
    /// The value of `-b` or `-B`, which starts `offset` bytes into it.
    BranchValue {
        offset: usize,
    },
    /// The value of another option.
    OtherValue,
    Positional,
}

/// Classifies `git worktree add` arguments. Only `-b`, `-B` and `--reason`
/// take a value. The value of a short option may be attached (`-bname`), also
/// after other short options (`-fb name`), and git accepts a shortened
/// `--reason`. Everything after `--` or `--end-of-options` is positional.
fn classify<S: AsRef<str>>(args: &[S]) -> Vec<Argument> {
    let mut next = None;
    let mut only_positional = false;
    args.iter()
        .map(|arg| {
            let arg = arg.as_ref();
            if let Some(value) = next.take() {
                return value;
            }
            if only_positional || arg == "-" || !arg.starts_with('-') {
                return Argument::Positional;
            }
            if matches!(arg, "--" | "--end-of-options") {
                only_positional = true;
            } else if "--reason".starts_with(arg) {
                next = Some(Argument::OtherValue);
            } else if !arg.starts_with("--") {
                match arg.find(['b', 'B']) {
                    Some(at) if at + 1 < arg.len() => {
                        return Argument::BranchValue { offset: at + 1 };
                    }
                    Some(_) => next = Some(Argument::BranchValue { offset: 0 }),
                    None => {}
                }
            }
            Argument::Option
        })
        .collect()
}

/// The index of the worktree path in `git worktree add` arguments: the first
/// one that is absolute or starts with `./`, `../` or `~` and is not the value
/// of `-b`, `-B` or `--reason`. Anything else is a ref to git, so `None` means
/// Yerd picks the path.
#[must_use]
pub fn find_path<S: AsRef<str>>(args: &[S]) -> Option<usize> {
    args.iter()
        .zip(classify(args))
        .position(|(arg, kind)| kind == Argument::Positional && is_path(arg.as_ref()))
}

fn is_path(arg: &str) -> bool {
    Path::new(arg).is_absolute()
        || ["./", "../", "~"]
            .iter()
            .any(|prefix| arg.starts_with(prefix))
}

/// The name to derive a default folder from: the value of `-b` or `-B`, else
/// the ref. `None` when the arguments name neither, or the ref is `-` (the
/// previous branch), so the caller has to ask for a path.
#[must_use]
pub fn name_from_args<S: AsRef<str>>(args: &[S]) -> Option<&str> {
    let kinds = classify(args);
    let branch = args.iter().zip(&kinds).find_map(|(arg, kind)| match kind {
        Argument::BranchValue { offset } => arg.as_ref().get(*offset..),
        _ => None,
    });
    branch
        .or_else(|| {
            args.iter()
                .zip(&kinds)
                .find(|(_, kind)| **kind == Argument::Positional)
                .map(|(arg, _)| arg.as_ref())
        })
        .filter(|name| !name.is_empty() && *name != "-")
}

/// `args` with `path` added where git expects it: before the ref when there is
/// one, else at the end.
#[must_use]
pub fn insert_path<S: AsRef<str>>(args: &[S], path: &str) -> Vec<String> {
    let mut out: Vec<String> = args.iter().map(|arg| arg.as_ref().to_owned()).collect();
    let at = classify(args)
        .iter()
        .position(|kind| *kind == Argument::Positional)
        .unwrap_or(out.len());
    out.insert(at, path.to_owned());
    out
}

/// The first `git worktree add` argument that is a name or path but starts with
/// `-`: the value of `-b` or `-B`, or a positional. Git passes the branch and
/// the ref on to `git branch`, which reads them as options, so both `-b -D` and
/// `-b x -- /w -D` can delete a branch. A lone `-` positional is git's name for
/// the previous branch and is fine.
#[must_use]
pub fn dashed_operand<S: AsRef<str>>(args: &[S]) -> Option<&str> {
    args.iter().zip(classify(args)).find_map(|(arg, kind)| {
        let arg = arg.as_ref();
        let (value, allowed) = match kind {
            Argument::BranchValue { offset } => (arg.get(offset..)?, false),
            Argument::Positional => (arg, arg == "-"),
            Argument::Option | Argument::OtherValue => return None,
        };
        (value.starts_with('-') && !allowed).then_some(value)
    })
}

/// Whether the last part of a worktree path starts with `-`. Without a ref git
/// names the new branch after the folder and passes that name to `git branch`,
/// which reads it as an option.
#[must_use]
pub fn dashed_folder(path: &Path) -> bool {
    normalize(path)
        .file_name()
        .is_some_and(|name| name.as_encoded_bytes().starts_with(b"-"))
}

/// Whether `git worktree add` arguments reset an existing branch (`-B`) or
/// override git's own refusals (`--force`), in any spelling git accepts: among
/// other short options (`-qf`), with the value attached (`-Bname`) or shortened
/// (`--fo`). A name that git would read as an option counts too, see
/// [`dashed_operand`] and [`dashed_folder`].
#[must_use]
pub fn overwrites<S: AsRef<str>>(args: &[S]) -> bool {
    let path = find_path(args).and_then(|at| args.get(at));
    dashed_operand(args).is_some()
        || path.is_some_and(|path| dashed_folder(Path::new(path.as_ref())))
        || args.iter().zip(classify(args)).any(|(arg, kind)| {
            let arg = arg.as_ref();
            let options = match kind {
                Argument::Option => arg,
                Argument::BranchValue { offset } => arg.get(..offset).unwrap_or_default(),
                Argument::OtherValue | Argument::Positional => "",
            };
            if options.starts_with("--") {
                let name = options.split('=').next().unwrap_or_default();
                name.len() > 2 && "--force".starts_with(name)
            } else {
                options.contains(['f', 'B'])
            }
        })
}

/// The `(branch, base)` of the shorthand `yerd worktree add <branch> [base]`:
/// one or two arguments, none of them an option or a path. `None` means the
/// arguments go to git as they are.
#[must_use]
pub fn branch_shorthand<S: AsRef<str>>(args: &[S]) -> Option<(&str, Option<&str>)> {
    let plain = args.iter().all(|arg| {
        let arg = arg.as_ref();
        !arg.is_empty() && !arg.starts_with('-') && !is_path(arg)
    });
    match args {
        [branch] if plain => Some((branch.as_ref(), None)),
        [branch, base] if plain => Some((branch.as_ref(), Some(base.as_ref()))),
        _ => None,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn entry(path: &str, branch: Option<&str>) -> GitWorktree {
        GitWorktree {
            path: PathBuf::from(path),
            head: Some("abc".to_owned()),
            branch: branch.map(str::to_owned),
            ..GitWorktree::default()
        }
    }

    #[test]
    fn parses_every_kind_of_entry() {
        let output = "worktree /code/shop\0HEAD abc\0branch refs/heads/main\0\0\
            worktree /code/shop/shop-feature a\0HEAD abc\0branch refs/heads/feature/a\0\0\
            worktree /code/detached\0HEAD abc\0detached\0\0\
            worktree /code/new\0HEAD abc\0branch refs/heads/new\0locked initializing\0\0\
            worktree /code/usb\0HEAD abc\0branch refs/heads/usb\0locked\0prunable gone\0\0";
        let got = parse_worktree_list(output).unwrap();
        let want = vec![
            entry("/code/shop", Some("main")),
            entry("/code/shop/shop-feature a", Some("feature/a")),
            entry("/code/detached", None),
            GitWorktree {
                locked: Some("initializing".to_owned()),
                ..entry("/code/new", Some("new"))
            },
            GitWorktree {
                locked: Some(String::new()),
                ..entry("/code/usb", Some("usb"))
            },
        ];
        assert_eq!(got, want);
        let initializing: Vec<bool> = got.iter().map(GitWorktree::is_initializing).collect();
        assert_eq!(initializing, [false, false, false, true, false]);
    }

    #[test]
    fn parses_a_bare_repository_and_a_multi_line_lock_reason() {
        let got = parse_worktree_list(
            "worktree /code/shop.git\0bare\0\0worktree /w\0HEAD a\0detached\0locked one\ntwo\0\0",
        )
        .unwrap();
        assert!(got.iter().map(|w| w.bare).eq([true, false]));
        assert_eq!(
            got.last().and_then(|w| w.locked.as_deref()),
            Some("one\ntwo")
        );
    }

    #[test]
    fn unreadable_output_is_an_error() {
        for output in ["", "\0\0", "fatal: not a git repository", "worktree \0\0"] {
            assert!(parse_worktree_list(output).is_err(), "{output:?}");
        }
    }

    #[test]
    fn new_worktrees_compares_by_path() {
        let before = [entry("/a", Some("main")), entry("/b", Some("x"))];
        let after = [
            entry("/a", Some("main")),
            entry("/b", Some("renamed")),
            entry("/c", Some("y")),
        ];
        let paths: Vec<&Path> = new_worktrees(&before, &after)
            .iter()
            .map(|w| w.path.as_path())
            .collect();
        assert_eq!(paths, [Path::new("/c")]);
        assert!(new_worktrees(&after, &before).is_empty());
    }

    #[test]
    fn normalize_table() {
        for (path, expected) in [
            ("/code/shop-a/.git", "/code/shop-a/.git"),
            (
                "/code/shop/.git/worktrees/a/../../../../shop-a/.git",
                "/code/shop-a/.git",
            ),
            ("/code/./shop//a/", "/code/shop/a"),
            ("/../../code", "/code"),
            ("/a/..", "/"),
            ("../a/../../b", "../../b"),
            ("a/..", ""),
        ] {
            assert_eq!(normalize(Path::new(path)), Path::new(expected), "{path}");
        }
    }

    #[test]
    fn path_and_name_table() {
        type Case<'a> = (&'a [&'a str], Option<usize>, Option<&'a str>);
        let cases: &[Case] = &[
            (&["/w/x", "feature"], Some(0), Some("/w/x")),
            (&["./x"], Some(0), Some("./x")),
            (&["-f", "../x", "main"], Some(1), Some("../x")),
            (&["~/x"], Some(0), Some("~/x")),
            (&["feature/x"], None, Some("feature/x")),
            (&["-b", "new", "origin/main"], None, Some("new")),
            (&["-B", "new", "/w/x"], Some(2), Some("new")),
            (&["-bnew", "main"], None, Some("new")),
            (&["-fb", "new"], None, Some("new")),
            (&["-b", "./odd"], None, Some("./odd")),
            (
                &["--lock", "--reason", "/mnt/usb", "feature"],
                None,
                Some("feature"),
            ),
            (&["--reason=/mnt/usb", "feature"], None, Some("feature")),
            (&["--rea", "/mnt/usb", "feature"], None, Some("feature")),
            (&["--detach", "HEAD~1"], None, Some("HEAD~1")),
            (&["--", "-odd"], None, Some("-odd")),
            (&["--", "/w/x"], Some(1), Some("/w/x")),
            (&["--end-of-options", "-b", "/w/x"], Some(2), Some("-b")),
            (
                &["-b", "--end-of-options", "/w/x"],
                Some(2),
                Some("--end-of-options"),
            ),
            (&["--detach"], None, None),
            (&["-"], None, None),
            (&["-b"], None, None),
            (&[], None, None),
        ];
        for (args, path, name) in cases {
            assert_eq!(find_path(args), *path, "{args:?}");
            assert_eq!(name_from_args(args), *name, "{args:?}");
        }
    }

    #[test]
    fn overwrites_table() {
        let cases: &[(&[&str], bool)] = &[
            (&["-B", "x"], true),
            (&["-Bx"], true),
            (&["-qB", "x"], true),
            (&["-qBx"], true),
            (&["-f"], true),
            (&["-qf"], true),
            (&["-fb", "x"], true),
            (&["-fbx"], true),
            (&["x", "--force"], true),
            (&["--forc"], true),
            (&["--fo"], true),
            (&["--f"], true),
            (&["--force=x"], true),
            (&["--reason", "--", "-f"], true),
            (&["--rea", "--", "-f"], true),
            (&["-b", "x", "-f"], true),
            (&["-b", "fix"], false),
            (&["-bfix"], false),
            (&["-qbB"], false),
            (&["-q", "--detach", "-d"], false),
            (&["--reason", "--force"], false),
            (&["--reason=-f"], false),
            (&["--", "-f"], true),
            (&["--", "--force"], true),
            (&["--end-of-options", "-f"], true),
            (&["--", "main"], false),
            (&["--end-of-options", "main"], false),
            (&["--"], false),
            (&["-"], false),
            (&["./-f"], true),
            (&["/abs/--set-upstream-to=x"], true),
            (&["-b", "x", "/abs/-f", "main"], true),
            (&["--detach", "/abs/-f/"], true),
            (&["/abs/a-b"], false),
            (&["/abs/-dir/ok"], false),
            (&["--detach", "feature/-f"], false),
            (&[], false),
        ];
        for (args, want) in cases {
            assert_eq!(overwrites(args), *want, "{args:?}");
        }
    }

    #[test]
    fn dashed_folder_table() {
        for (path, want) in [
            ("/abs/--set-upstream-to=x", true),
            ("/abs/-f", true),
            ("/abs/./-f", true),
            ("/abs/-f/", true),
            ("/abs/-f/.", true),
            ("/abs/-f/x/..", true),
            ("./-f", true),
            ("/abs/a-b", false),
            ("/abs/-dir/ok", false),
            ("/", false),
        ] {
            assert_eq!(dashed_folder(Path::new(path)), want, "{path}");
        }
    }

    #[test]
    fn dashed_operand_table() {
        let cases: &[(&[&str], Option<&str>)] = &[
            (&["-b", "-f", "/w", "victim"], Some("-f")),
            (&["-b", "-D"], Some("-D")),
            (&["-b", "-d"], Some("-d")),
            (&["-b", "-M"], Some("-M")),
            (&["-b", "-m"], Some("-m")),
            (&["-b", "--force"], Some("--force")),
            (&["-b", "--"], Some("--")),
            (&["-B", "-D"], Some("-D")),
            (&["-b-D"], Some("-D")),
            (&["-b--force"], Some("--force")),
            (&["-B-D"], Some("-D")),
            (&["-qb", "-D"], Some("-D")),
            (&["-qb-D"], Some("-D")),
            (&["-b", "ok", "-b", "-D"], Some("-D")),
            (&["/w", "main", "-b", "-D"], Some("-D")),
            (&["-b", "feature"], None),
            (&["-b", "a-D"], None),
            (&["-bfix"], None),
            (&["-b"], None),
            (&["--detach", "-q", "/w"], None),
            (&["--reason", "-D"], None),
            (&["-b", "-"], Some("-")),
            (&["-b", "x", "--", "/w", "-D"], Some("-D")),
            (&["-b", "x", "--", "/w", "-f"], Some("-f")),
            (&["-b", "x", "--", "-D", "/w"], Some("-D")),
            (&["-b", "x", "--end-of-options", "/w", "-D"], Some("-D")),
            (&["-b", "x", "--end-of-options", "-D"], Some("-D")),
            (&["--", "-odd"], Some("-odd")),
            (&["--", "/w", "--"], Some("--")),
            (&["--", "/w", "main"], None),
            (&["--end-of-options", "/w", "main"], None),
            (&["-b", "x", "--", "/w", "-"], None),
            (&["/w", "-"], None),
            (&["./-f", "main"], None),
            (&[], None),
        ];
        for (args, want) in cases {
            assert_eq!(dashed_operand(args), *want, "{args:?}");
            if want.is_some() {
                assert!(overwrites(args), "{args:?}");
            }
        }
    }

    #[test]
    fn insert_path_goes_before_the_ref() {
        let cases: &[(&[&str], &[&str])] = &[
            (&["feature"], &["P", "feature"]),
            (&["-b", "new", "main"], &["-b", "new", "P", "main"]),
            (&["-b", "new"], &["-b", "new", "P"]),
            (
                &["--reason", "why", "--lock", "feature"],
                &["--reason", "why", "--lock", "P", "feature"],
            ),
            (&["--", "feature"], &["--", "P", "feature"]),
            (
                &["--end-of-options", "feature"],
                &["--end-of-options", "P", "feature"],
            ),
        ];
        for (args, want) in cases {
            assert_eq!(insert_path(args, "P"), *want, "{args:?}");
        }
    }

    #[test]
    fn branch_shorthand_table() {
        type Case<'a> = (&'a [&'a str], Option<(&'a str, Option<&'a str>)>);
        let cases: &[Case] = &[
            (&["feature/x"], Some(("feature/x", None))),
            (&["feature/x", "main"], Some(("feature/x", Some("main")))),
            (&["../x", "main"], None),
            (&["x", "./y"], None),
            (&["-b", "x"], None),
            (&["a", "b", "c"], None),
            (&[""], None),
            (&[], None),
        ];
        for (args, want) in cases {
            assert_eq!(branch_shorthand(args), *want, "{args:?}");
        }
    }
}
