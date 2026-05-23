use crate::support::TestOutputExt;
use crate::support::project::ProjectBuilder;

const FS_IMPORTS: &str = r#"
import "../../lib/fs"
import "../../lib/testing/expect"
"#;

fn run_case(project_name: &str, fixture_files: &[(&str, &str)], test_body: &str) {
    let test_code = format!("{FS_IMPORTS}\n{test_body}\n");
    let mut builder = ProjectBuilder::new(project_name).test_file("fs_dir", &test_code);
    for (path, content) in fixture_files {
        builder = builder.raw_file(path, content);
    }
    builder
        .build()
        .acton()
        .test()
        .run()
        .success()
        .assert_passed(1);
}

#[test]
fn fs_read_dir_lists_sorted_entry_names_and_type_checks_distinguish_files_and_dirs() {
    run_case(
        "y-stdlib-fs-readdir-and-types",
        &[
            ("data/b.txt", "b"),
            ("data/a.txt", "a"),
            ("data/sub/keep.txt", "keep"),
        ],
        r#"
get fun `test y stdlib fs readdir and type checks`() {
    val entries = fs.readDir("data")!;
    expect(entries.size()).toEqual(3);

    // Sorted lexicographically and deterministic regardless of host order.
    expect(entries.get(0) as string).toEqual("a.txt");
    expect(entries.get(1) as string).toEqual("b.txt");
    expect(entries.get(2) as string).toEqual("sub");

    expect(fs.isFile("data/a.txt")).toEqual(true);
    expect(fs.isDir("data/a.txt")).toEqual(false);

    expect(fs.isDir("data/sub")).toEqual(true);
    expect(fs.isFile("data/sub")).toEqual(false);

    expect(fs.isFile("data/missing")).toEqual(false);
    expect(fs.isDir("data/missing")).toEqual(false);
}
"#,
    );
}

#[test]
fn fs_read_dir_returns_null_for_missing_path_and_for_a_regular_file() {
    run_case(
        "y-stdlib-fs-readdir-null-cases",
        &[("data/a.txt", "a")],
        r#"
get fun `test y stdlib fs readdir null cases`() {
    // Missing directory and a path that is a regular file both yield null.
    expect(fs.readDir("data/missing")).toBeNull();
    expect(fs.readDir("data/a.txt")).toBeNull();

    // An existing, empty-of-subdirs directory still lists its files.
    val entries = fs.readDir("data")!;
    expect(entries.size()).toEqual(1);
    expect(entries.get(0) as string).toEqual("a.txt");
}
"#,
    );
}
