//! The model of `study-words`, held to cases of this file's own: `design/briefs/WORDS.md`, 4.2 to 4.6.
//!
//! The cases of `rust/node/pins-words/program.json` are held by `tests/commands.rs`, which runs them all and compares
//! the bytes. The cases here are ones that file has not. Each is written out with what the command is to print and
//! the number it is to end with, worked out by hand from the brief and from `PINS_SHAPE.md`. Where a case shows a
//! reading that neither settles, its comment says A READING: `README.md` lists them. A case that the pins have since
//! been given is gone from here. They use the stores and the sources of the pins folder, and git has to be on the
//! `PATH`.

use ciris_study::json::{read, Value};
use std::path::Path;
use study_node_referee::program::run;

/// The pins folder of brief 3 in this repository.
const PINS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../pins-words");

/// The file the store `cases/one` names, at the first commit of the source `alpha`, and the store's place for it.
const ONE: &str = "2c8b08da5ce60398e1f19af0e5dccc744df274b826abe585eaba68c525434806";
const FIRST: &str = "0d91f710ad251b7b635a8b4092c8fa66be2b6c82";
/// The file the first record of the store `cases/two` names. Its second record names `ONE`.
const TWO: &str = "27dd8ed44a83ff94d557f9fd0412ed5a8cbca69ea04922d88c01184a07300a5a";
/// The record of the store `cases/packed`, and the file that store holds.
const RECORD: &str = "f382c68be9f90ddbe479a785e59b3408e3168c6688067ec5e26c9711bb678f9d";
const KEPT: &str = "bd263d827499a5472ed37176a4f5b701c4a8bc568ad8f6e7e558ae7b943dba79";

const NOTHING_WANTED: &str = "0 wanted: 0 already there, 0 copied, 0 fetched, 0 missing\n";
const ONE_MISSING: &str = "1 wanted: 0 already there, 0 copied, 0 fetched, 1 missing\n";
const ONE_FETCHED: &str = "1 wanted: 0 already there, 0 copied, 1 fetched, 0 missing\n";

/// Where every command of this file is to write, and the source most of them are given.
const BLOBS: &str = "{here}/blobs";
const ALPHA: &str = "pins/alpha={source:alpha}";

/// One case, written as `program.json` writes one. `env` is the members of its `env`, or nothing.
fn case(name: &str, git: bool, env: &str, steps: &[String]) -> String {
    let env = if env.is_empty() { String::new() } else { format!("\"env\":{{{env}}}, ") };
    format!(
        "{{\"name\": \"{name}\", \"about\": \"\", \"covers\": [], \"withholds\": [], {env}\"git\": {git}, \
         \"steps\": [{}]}}",
        steps.join(", ")
    )
}

/// A step that copies a store of the pins, `stores/cases/NAME`, into the case's folder.
fn tree(name: &str, to: &str) -> String {
    format!("{{\"tree\": \"cases/{name}\", \"to\": \"{to}\"}}")
}

/// A step of one member, a path: `mkdir` and `remove`.
fn at(step: &str, path: &str) -> String {
    format!("{{\"{step}\": \"{path}\"}}")
}

/// A step that makes a link at a path, with a target as its text.
fn link(path: &str, target: &str) -> String {
    format!("{{\"link\": \"{path}\", \"to\": \"{target}\"}}")
}

/// A step that writes a file with a text.
fn put(path: &str, text: &str) -> String {
    let text = text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n");
    format!("{{\"put\": \"{path}\", \"text\": \"{text}\"}}")
}

/// The last step: the command's arguments.
fn command(arguments: &[&str]) -> String {
    let written: Vec<String> = arguments.iter().map(|argument| format!("\"{argument}\"")).collect();
    format!("{{\"run\": [{}]}}", written.join(", "))
}

/// `gather` of the store `s` into the blob folder, with these given before the store.
fn gather(more: &[&str]) -> String {
    command(&[&["gather", "--to", BLOBS][..], more, &["s"][..]].concat())
}

/// A `files.jsonl` of one line, which names the file `ONE` at a place of the repository `pins/alpha`.
fn named_at(commit: &str, at: &str) -> String {
    let line =
        format!("{{\"at\":\"{at}\",\"commit\":\"{commit}\",\"digest\":\"sha-256:{ONE}\",\"repo\":\"pins/alpha\"}}\n");
    put("s/files.jsonl", &line)
}

/// The pins the referee gives for some cases, in order.
fn pins(cases: &[String]) -> Result<Vec<Value>, String> {
    let program = format!("{{\"spec\": \"ciris/study-words-pins/0\", \"cases\": [{}]}}", cases.join(", "));
    let sources = std::fs::read(Path::new(PINS).join("sources.json")).expect("sources.json");
    let (text, counted) = run(program.as_bytes(), &sources, &Path::new(PINS).join("stores"))?;
    assert!(text.ends_with("}\n") && text.lines().count() == 1, "the pins are one line");
    let doc = read(text.as_bytes()).expect("the pins are JSON");
    let pins = doc.get("cases").and_then(Value::as_list).expect("the pins of the cases").to_vec();
    let counts = (pins.len(), counted.cases, counted.ends.iter().sum::<usize>());
    assert_eq!(counts, (cases.len(), cases.len(), cases.len()));
    Ok(pins)
}

/// What a pin holds, read for a comparison: the number, the output, the refusal, how a refusal begins, and the blob
/// folder's files, each by its name and whether its bytes hash to that name.
#[derive(Debug, PartialEq, Eq)]
struct Pin {
    ends: u8,
    out: String,
    refusal: Option<String>,
    begins: Option<String>,
    blobs: Option<Vec<(String, bool)>>,
}

fn pin_of(pin: &Value) -> Pin {
    let text = |name: &str| match pin.get(name) {
        Some(Value::Str(text)) => Some(text.clone()),
        Some(Value::Null) => None,
        other => panic!("{name} is {other:?}"),
    };
    let ends: u8 = pin.get("ends").and_then(Value::as_int).expect("ends").text().parse().expect("a small number");
    // `usage` is true where the command ended with 2, and nowhere else
    assert!(matches!(pin.get("usage"), Some(Value::Bool(usage)) if *usage == (ends == 2)), "{pin:?}");
    let file = |file: &Value| {
        let (name, sum) = (file.str_of("name").expect("name"), file.str_of("sha256").expect("sha256"));
        (name.to_string(), name == sum)
    };
    let blobs = match pin.get("blobs") {
        Some(Value::Null) => None,
        Some(files) => Some(files.as_list().expect("a list of files").iter().map(file).collect()),
        None => panic!("no blobs"),
    };
    Pin {
        ends,
        out: text("out").expect("out is a text"),
        refusal: text("refusal"),
        begins: text("refusal_begins"),
        blobs,
    }
}

/// A pin of a command that printed its lines: the number, the output, and the blobs, each under its own name.
fn printed(ends: u8, out: &str, blobs: &[&str]) -> Pin {
    let blobs = blobs.iter().map(|name| (name.to_string(), true)).collect();
    Pin { ends, out: out.to_string(), refusal: None, begins: None, blobs: Some(blobs) }
}

/// A pin of a command that refused with one whole line, before the blob folder was made.
fn refused(line: &str) -> Pin {
    Pin { ends: 3, out: String::new(), refusal: Some(line.to_string()), begins: None, blobs: None }
}

/// A pin of a command whose refusal ends in the system's own words: how the line begins, and the blobs.
fn refused_from(begins: &str, blobs: Option<&[&str]>) -> Pin {
    let blobs = blobs.map(|names| names.iter().map(|name| (name.to_string(), true)).collect());
    Pin { ends: 3, out: String::new(), refusal: None, begins: Some(begins.to_string()), blobs }
}

fn missing(word: &str) -> String {
    format!("  missing  sha-256:{ONE}: {word}\n{ONE_MISSING}")
}

/// A program that is there on this machine and ends with this word's number whatever it is asked: `false` with 1,
/// `true` with 0. None where the machine has neither place for it.
fn program_named(word: &str) -> Option<String> {
    ["/bin", "/usr/bin"].iter().map(|folder| format!("{folder}/{word}")).find(|path| Path::new(path).is_file())
}

#[test]
fn cases_the_pins_have_not() {
    let one = tree("one", "s");
    let packed = tree("packed", "s");
    let pack = |stores: &[&str]| command(&[&["pack", "--to", BLOBS][..], stores].concat());
    let not_found = |word: &str| missing(&format!("not_found: pins/alpha@{FIRST}:docs/one.txt {word}"));
    let mut cases: Vec<(String, Pin)> = vec![
        // 4.4 and `PINS_SHAPE.md`: git is found on the `PATH` of the command's environment, and a case's `env` may
        // set that again
        (
            case(
                "the_cases_own_path",
                true,
                "\"PATH\": \"{here}/nobin\"",
                &[one.clone(), at("mkdir", "nobin"), gather(&["--source", ALPHA])],
            ),
            refused_from("no_git: ", None),
        ),
        // 4.6 and `PINS_SHAPE.md`: a store whose path is no folder is in the refusal as the crate writes a path. The
        // pins give `./nowhere/`. This is a third way to write it.
        (
            case("a_store_not_there_written_a_third_way", true, "", &[pack(&[".//nowhere/."])]),
            refused("not_a_store: nowhere"),
        ),
        // 4.6: the command is run in the case's folder, so a BLOBS that does not begin with `/` is made there
        (
            case(
                "a_blob_folder_from_the_cases_folder",
                false,
                "",
                &[tree("kept", "s"), command(&["gather", "--to", "blobs", "s"])],
            ),
            printed(0, NOTHING_WANTED, &[]),
        ),
        // 4.2: the source's folder written another way is the source
        (
            case(
                "a_source_written_another_way",
                true,
                "",
                &[one.clone(), gather(&["--source", "pins/alpha={source:beta}/../alpha/."])],
            ),
            printed(0, ONE_FETCHED, &[ONE]),
        ),
        // 4.6, steps 3, 4 and 6, and `PINS_SHAPE.md`: BLOBS is a path that goes through a file, so nothing is there
        // and it is no `not_a_folder`. The pins have this for `gather`. `pack` makes the folder at step 6 too, and it
        // cannot be made. A store that is not there is met first, at step 4.
        (
            case(
                "a_blob_folder_under_a_file_for_pack",
                false,
                "",
                &[packed.clone(), put("afile", "a file\n"), command(&["pack", "--to", "{here}/afile/blobs", "s"])],
            ),
            refused_from("cannot_read: {here}/afile/blobs: ", None),
        ),
        (
            case(
                "the_same_and_a_store_not_there",
                false,
                "",
                &[put("afile", "a file\n"), command(&["pack", "--to", "{here}/afile/blobs", "nowhere"])],
            ),
            refused("not_a_store: nowhere"),
        ),
        // 4.3: the two stores of the pins' case `wanted_where_it_is_first_wanted`, with nothing in the way. The
        // first holds `ONE`, and the second's records want `TWO` and then `ONE`: one file is fetched and one copied,
        // whichever is written first.
        (
            case(
                "two_stores_with_nothing_in_the_way",
                true,
                "",
                &[
                    tree("holds_one", "k"),
                    tree("two", "s"),
                    command(&["gather", "--to", BLOBS, "--source", ALPHA, "k", "s"]),
                ],
            ),
            printed(0, "2 wanted: 0 already there, 1 copied, 1 fetched, 0 missing\n", &[TWO, ONE]),
        ),
        // 4.4: a caller's `GIT_GLOB_PATHSPECS` is taken out, and a path is read as it is written. The pins have
        // paths with `*` in them that are the names of files. This one would match `docs/one.txt` as a pattern, and
        // names no file.
        (
            case(
                "a_pattern_is_a_name_all_the_same",
                true,
                "\"GIT_GLOB_PATHSPECS\": \"1\"",
                &[one.clone(), named_at(FIRST, "docs/o*.txt"), gather(&["--source", ALPHA])],
            ),
            printed(1, &missing(&format!("not_found: pins/alpha@{FIRST}:docs/o*.txt path")), &[]),
        ),
        // 4.2: WHERE is an address or a path, as git takes one for the `url` of a remote, and never the name of a
        // remote. The pins define the remote by `GIT_CONFIG_COUNT`. This one is defined by `GIT_CONFIG_PARAMETERS`:
        // the name is a path with nothing at it all the same.
        (
            case(
                "a_remote_that_git_config_parameters_names",
                true,
                "\"GIT_CONFIG_PARAMETERS\": \"'remote.nick.url'='{source:alpha}'\"",
                &[one.clone(), gather(&["--source", "pins/alpha=nick"])],
            ),
            printed(1, &not_found("commit"), &[]),
        ),
        // The caller's settings may rewrite WHERE (`url.BASE.insteadOf`), and that holds for a text that is also a
        // remote's name: the settings define the remote `nick` at a path with nothing at it, and say that `nick` is
        // read as the source. Read as an address, `nick` is the source. Looked up as a name, it would be the remote,
        // and the place `commit`.
        (
            case(
                "a_remotes_name_that_a_setting_rewrites",
                true,
                "\"GIT_CONFIG_COUNT\": \"2\", \"GIT_CONFIG_KEY_0\": \"remote.nick.url\", \
                 \"GIT_CONFIG_VALUE_0\": \"{here}/nothing\", \"GIT_CONFIG_KEY_1\": \"url.{source:alpha}.insteadOf\", \
                 \"GIT_CONFIG_VALUE_1\": \"nick\"",
                &[one.clone(), gather(&["--source", "pins/alpha=nick"])],
            ),
            printed(0, ONE_FETCHED, &[ONE]),
        ),
        // A remote of the caller's changes nothing for a source that is given by its path. The remote here has the
        // name the model itself first asks git under: git would then have two addresses under that name and answer
        // with the caller's, so the model asks under another.
        (
            case(
                "a_remote_of_the_callers_changes_nothing",
                true,
                "\"GIT_CONFIG_COUNT\": \"1\", \"GIT_CONFIG_KEY_0\": \"remote.study-node-referee-0.url\", \
                 \"GIT_CONFIG_VALUE_0\": \"{here}/nothing\"",
                &[one.clone(), gather(&["--source", ALPHA])],
            ),
            printed(0, ONE_FETCHED, &[ONE]),
        ),
        // 4.6: a bad `--source` is step 2, and comes before anything is asked of BLOBS: an empty text for BLOBS is
        // not modelled, and this command does not come to it
        (
            case(
                "a_bad_source_before_an_empty_blob_folder",
                true,
                "",
                &[command(&["gather", "--to", "", "--source", "nothing", "s"])],
            ),
            refused("bad_source: nothing"),
        ),
        // a WHERE that begins with `-` is an address like any other, with nothing at it
        (
            case("a_source_that_begins_with_a_dash", true, "", &[one.clone(), gather(&["--source", "pins/alpha=-x"])]),
            printed(1, &not_found("commit"), &[]),
        ),
        // 4.6, step 6: where git was started, a new folder is made under the system's temporary folder before BLOBS
        // is made. The pins have a temporary folder that is not there. Here a file is where the caller says that
        // folder is: `cannot_read` with the path the environment gives, and no blob folder.
        (
            case(
                "a_file_for_a_temporary_folder",
                true,
                "\"TMPDIR\": \"{here}/afile\"",
                &[one.clone(), put("afile", "a file\n"), gather(&["--source", ALPHA])],
            ),
            refused_from("cannot_read: {here}/afile: ", None),
        ),
        // the temporary folder comes before the blob folder, which cannot be made here either
        (
            case(
                "the_temporary_folder_before_the_blob_folder",
                true,
                "\"TMPDIR\": \"{here}/afile\"",
                &[
                    one.clone(),
                    put("afile", "a file\n"),
                    command(&["gather", "--to", "{here}/afile/blobs", "--source", ALPHA, "s"]),
                ],
            ),
            refused_from("cannot_read: {here}/afile: ", None),
        ),
        // and after git is looked for: with no git, `no_git`
        (
            case(
                "no_git_before_the_temporary_folder",
                false,
                "\"TMPDIR\": \"{here}/afile\"",
                &[one.clone(), put("afile", "a file\n"), gather(&["--source", ALPHA])],
            ),
            refused_from("no_git: ", None),
        ),
        // `pack` starts no git, so it makes no such folder and is not refused
        (
            case(
                "no_temporary_folder_for_pack",
                true,
                "\"TMPDIR\": \"{here}/afile\"",
                &[packed.clone(), put("afile", "a file\n"), pack(&["s"])],
            ),
            printed(0, "1 records and 1 files of 1 stores: 2 written, 0 already there\n", &[KEPT, RECORD]),
        ),
        // a temporary folder in the case's folder, which is there
        (
            case(
                "a_temporary_folder_of_the_cases_own",
                true,
                "\"TMPDIR\": \"{here}/t\"",
                &[one.clone(), at("mkdir", "t"), gather(&["--source", ALPHA])],
            ),
            printed(0, ONE_FETCHED, &[ONE]),
        ),
    ];
    // 4.6: `no_git` where git cannot be started. A READING: a git that starts and does not answer `--version`,
    // ending with another number than 0, cannot be started either. `PINS_SHAPE.md` says the program does so, the
    // brief does not, and no case of the pins shows it. The git here is a link to the system's `false`.
    if let Some(no) = program_named("false") {
        cases.push((
            case(
                "a_git_that_does_not_answer",
                true,
                "\"PATH\": \"{here}/bin\"",
                &[one.clone(), link("bin/git", &no), gather(&["--source", ALPHA])],
            ),
            refused_from("no_git: ", None),
        ));
    }
    let written: Vec<String> = cases.iter().map(|(case, _)| case.clone()).collect();
    let got: Vec<Pin> = pins(&written).expect("the cases are modelled").iter().map(pin_of).collect();
    assert_eq!(got.len(), cases.len());
    for ((case, want), got) in cases.iter().zip(&got) {
        assert_eq!(got, want, "{case}");
    }
}

#[test]
fn a_source_that_is_not_modelled_stops_the_run() {
    let one = tree("one", "s");
    let stopped = |name: &str, steps: &[String]| {
        let why = pins(&[case(name, true, "", steps)]).expect_err("no pin");
        assert!(why.contains(name) && why.contains("not modelled"), "{why}");
    };
    // an address of the kind `file://`, which git reads as the folder: the referee reads sources by their folders
    // alone, and says so in place of a pin
    stopped("an_address", &[one.clone(), gather(&["--source", "pins/alpha=file://{source:alpha}"])]);

    // a folder with what git looks for in a repository, which the description did not make: named as it is, and
    // named without the `.git` that git would add
    let other = [put("other.git/HEAD", "ref: refs/heads/main\n"), at("mkdir", "other.git/objects")];
    for (name, given) in [("another_repository", "{here}/other.git"), ("the_same_by_its_short_name", "{here}/other")] {
        let source = format!("pins/alpha={given}");
        stopped(name, &[one.clone(), other[0].clone(), other[1].clone(), gather(&["--source", &source])]);
    }

    // a git that ends with 0 whatever it is asked, and so has an address for every remote: the model asks under
    // eight names and then says so. The git here is a link to the system's `true`.
    if let Some(yes) = program_named("true") {
        let steps = [one.clone(), link("bin/git", &yes), gather(&["--source", ALPHA])];
        let why = pins(&[case("a_git_that_says_yes", true, "\"PATH\": \"{here}/bin\"", &steps)]).expect_err("no pin");
        assert!(why.contains("a_git_that_says_yes") && why.contains("not modelled"), "{why}");
    }
}

#[test]
fn a_case_that_cannot_be_done_stops_the_run() {
    let last = command(&["gather", "--to", BLOBS, "s"]);
    let not_described = command(&["gather", "--to", BLOBS, "--source", "a={source:nope}", "s"]);
    for (name, steps, said) in [
        ("a_step_not_known", vec!["{\"copy\": \"a\", \"to\": \"b\"}".to_string(), last.clone()], "a step is not known"),
        ("a_path_that_leaves", vec![at("mkdir", "../out"), last.clone()], "leaves the case's folder"),
        ("a_path_from_the_root", vec![put("/tmp/out", ""), last.clone()], "leaves the case's folder"),
        ("a_tree_that_leaves", vec![tree("../../stores/cases/one", "s"), last.clone()], "leaves the folder"),
        ("no_run", vec![at("mkdir", "s")], "the last step is not a run alone"),
        (
            "a_run_with_more",
            vec!["{\"run\": [\"gather\"], \"to\": \"s\"}".to_string()],
            "the last step is not a run alone",
        ),
        ("a_source_not_described", vec![not_described], "names a source that is not described"),
        // an empty text for BLOBS: the brief does not say what the command does with it
        ("an_empty_text_for_blobs", vec![command(&["gather", "--to", "", "s"])], "not settled"),
    ] {
        let why = pins(&[case(name, true, "", &steps)]).expect_err("no pin");
        assert!(why.contains(name) && why.contains(said), "{name}: {why}");
    }
    // two cases of one name, and a file that is no `program.json`
    let twice =
        [case("twice", true, "", std::slice::from_ref(&last)), case("twice", true, "", std::slice::from_ref(&last))];
    let why = pins(&twice).expect_err("no pin");
    assert!(why.contains("two cases are named twice"), "{why}");
    let sources = std::fs::read(Path::new(PINS).join("sources.json")).expect("sources.json");
    let stores = Path::new(PINS).join("stores");
    let run_text = |program: &str, sources: &[u8]| run(program.as_bytes(), sources, &stores).map(|(text, _)| text);
    assert!(run_text("{\"spec\": \"ciris/study-node-pins/0\", \"cases\": []}", &sources).is_err());
    assert!(run_text("{\"spec\": \"ciris/study-words-pins/0\", \"cases\": []}", b"{}").is_err());
    let none = run_text("{\"spec\": \"ciris/study-words-pins/0\", \"cases\": []}", &sources);
    assert_eq!(none.as_deref(), Ok("{\"cases\":[],\"spec\":\"ciris/study-words-pins/0\"}\n"));
}
