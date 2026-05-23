use crate::support::TestOutputExt;
use crate::support::project::ProjectBuilder;

const JSON_IMPORTS: &str = r#"
import "../../lib/json"
import "../../lib/testing/expect"
"#;

fn run_case(project_name: &str, test_body: &str) {
    let test_code = format!("{JSON_IMPORTS}\n{test_body}\n");

    ProjectBuilder::new(project_name)
        .test_file("json_build", &test_code)
        .build()
        .acton()
        .test()
        .run()
        .success()
        .assert_passed(1);
}

#[test]
fn json_build_assembles_object_and_round_trips_through_the_reader() {
    run_case(
        "z-stdlib-json-build-roundtrip",
        r#"
get fun `test z stdlib json build round trips`() {
    val doc = json.beginObject();
    json.setString(doc, "name", "Demo");
    json.setInt(doc, "decimals", 9);
    json.setBool(doc, "mintable", true);
    json.setBool(doc, "frozen", false);
    expect(json.setRaw(doc, "tags", "[10, 20]")).toEqual(true);
    val out = json.build(doc)!;

    // Read back through the decoder (independent of field order).
    expect(json.getString(out, "/name")!).toEqual("Demo");
    expect(json.getInt(out, "/decimals")).toEqual(9);
    expect(json.getBool(out, "/mintable")!).toEqual(true);
    expect(json.getBool(out, "/frozen")!).toEqual(false);
    expect(json.getInt(out, "/tags/0")).toEqual(10);
    expect(json.getInt(out, "/tags/1")).toEqual(20);
}
"#,
    );
}

#[test]
fn json_set_raw_rejects_invalid_json_and_build_consumes_handle() {
    run_case(
        "z-stdlib-json-build-invalid-and-consume",
        r#"
get fun `test z stdlib json set raw invalid and build consumes handle`() {
    val doc = json.beginObject();
    json.setInt(doc, "n", 1);

    // Invalid JSON is rejected and leaves the document unchanged.
    expect(json.setRaw(doc, "bad", "not json")).toEqual(false);

    val out = json.build(doc)!;
    expect(json.getInt(out, "/n")).toEqual(1);
    expect(json.exists(out, "/bad")).toEqual(false);

    // build() frees the handle, so a second build returns null.
    expect(json.build(doc)).toBeNull();
}
"#,
    );
}

#[test]
fn json_set_int_writes_big_values_with_full_precision() {
    run_case(
        "z-stdlib-json-build-bigint",
        r#"
get fun `test z stdlib json build big int`() {
    val doc = json.beginObject();
    json.setInt(doc, "big", 123456789012345678901234567890);
    val out = json.build(doc)!;

    // Values beyond 64 bits are written as JSON strings and read back losslessly.
    expect(json.getInt(out, "/big")).toEqual(123456789012345678901234567890);
}
"#,
    );
}
