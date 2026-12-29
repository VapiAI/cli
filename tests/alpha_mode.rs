use fern_cli_sdk::{app::CliApp, openapi::OpenApiBinding};
use serde_json::Value;

const SPEC: &str = r##"
openapi: 3.0.3
info: {title: Catalog, version: '1'}
servers: [{url: 'http://127.0.0.1:1'}]
tags:
  - {name: Catalog, description: Browse items}
  - {name: Workshop, description: Experiment with prototypes}
x-fern-groups:
  catalog: {description: Shared group}
  workshop: {description: Hidden group}
paths:
  /items:
    get:
      operationId: listItems
      tags: [Catalog]
      x-fern-sdk-group-name: catalog
      x-fern-sdk-method-name: list
      responses:
        '200':
          description: Items
          content:
            application/json:
              schema: {$ref: '#/components/schemas/Shared'}
    post:
      operationId: prototypeItem
      tags: [Catalog]
      x-fern-sdk-group-name: [catalog]
      x-fern-sdk-method-name: prototype
      x-fern-availability: alpha
      requestBody:
        required: true
        content:
          application/json:
            schema: {$ref: '#/components/schemas/Prototype'}
      responses:
        '204': {description: Created}
  /items/beta:
    get:
      operationId: betaItem
      x-fern-sdk-group-name: catalog
      x-fern-sdk-method-name: beta-item
      x-fern-availability: beta
      responses:
        '204': {description: OK}
  /items/preview:
    get:
      operationId: previewItem
      x-fern-sdk-group-name: catalog
      x-fern-sdk-method-name: preview-item
      x-fern-availability: preview
      responses:
        '204': {description: OK}
  /prototype:
    get:
      operationId: exhibitPrototype
      tags: [Workshop]
      x-fern-sdk-group-name: workshop
      x-fern-sdk-method-name: exhibit
      x-fern-availability: alpha
      responses:
        '200': {$ref: '#/components/responses/PrototypeResponse'}
components:
  responses:
    PrototypeResponse:
      description: Prototype response
      content:
        application/json:
          schema: {$ref: '#/components/schemas/Prototype'}
  schemas:
    Shared:
      type: object
      properties:
        node: {$ref: '#/components/schemas/Node'}
      discriminator:
        propertyName: kind
        mapping:
          special: '#/components/schemas/Special'
    Node:
      type: object
      properties:
        next: {$ref: '#/components/schemas/Node'}
    Special: {type: object}
    Prototype:
      type: object
      properties:
        shared: {$ref: '#/components/schemas/Shared'}
        details: {$ref: '#/components/schemas/PrototypeDetails'}
        special: {$ref: '#/components/schemas/Special'}
    PrototypeDetails: {type: object}
    DetachedPrototype: {type: object, x-fern-availability: alpha}
    Standalone: {type: object}
"##;

fn invoke(app: CliApp, args: &[&str]) -> (i32, String) {
    let mut output = Vec::new();
    let code = app.try_run_from_with_output(args.iter().copied(), &mut output);
    (code, String::from_utf8(output).unwrap())
}

fn run(args: &[&str]) -> (i32, String) {
    invoke(
        CliApp::new("fixture")
            .alpha_mode()
            .binding(OpenApiBinding::new().spec(SPEC)),
        &["fixture"]
            .into_iter()
            .chain(args.iter().copied())
            .collect::<Vec<_>>(),
    )
}

fn success(args: &[&str]) -> String {
    let (status, output) = run(args);
    assert_eq!(status, 0, "{output}");
    output
}

#[test]
fn text_and_json_help_follow_alpha_mode() {
    let root = success(&["--help"]);
    assert!(root.contains("--alpha"));
    assert!(!root.contains("workshop"));
    assert!(success(&["--alpha", "--help"]).contains("workshop"));

    let group = success(&["catalog", "--help"]);
    assert!(group.contains("beta-item"));
    assert!(group.contains("preview-item"));
    assert!(!group.contains("prototype"));
    assert!(success(&["catalog", "--alpha", "--help"]).contains("prototype"));
    assert!(success(&["catalog", "prototype", "--alpha", "--help"]).contains("[ALPHA]"));

    for args in [&["--schema"][..], &["--help", "--format", "json"][..]] {
        let default: Value = serde_json::from_str(&success(args)).unwrap();
        assert_eq!(default["operations"].as_array().unwrap().len(), 3);
        assert!(default["globalFlags"]
            .as_array()
            .unwrap()
            .iter()
            .any(|flag| flag["flag"] == "--alpha"));
        let alpha: Value = serde_json::from_str(&success(&[&["--alpha"], args].concat())).unwrap();
        assert_eq!(alpha["operations"].as_array().unwrap().len(), 5);
        assert!(alpha["operations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|op| { op["operation"] == "catalog.prototype" && op["availability"] == "alpha" }));
    }
}

#[test]
fn scoped_discovery_and_execution_require_opt_in() {
    for args in [
        &["catalog", "prototype", "--schema"][..],
        &["catalog", "prototype", "--help"][..],
        &["catalog", "prototype", "--dry-run", "--json", "{}"][..],
        &[
            "catalog",
            "prototype",
            "--dry-run",
            "--json",
            "{}",
            "--",
            "--alpha",
        ][..],
        &["workshop", "exhibit", "--dry-run"][..],
    ] {
        let (status, output) = run(args);
        assert_ne!(status, 0, "{output}");
        assert!(output.contains("fixture --alpha --help"), "{output}");
        assert!(!output.contains("PrototypeDetails"), "{output}");
    }
    let schema: Value =
        serde_json::from_str(&success(&["--alpha", "catalog", "prototype", "--schema"])).unwrap();
    assert_eq!(schema["availability"], "alpha");
    assert_eq!(schema["input"]["properties"]["details"]["location"], "body");
    let group_schema = success(&["catalog", "--schema"]);
    assert!(!group_schema.contains("prototype"));
    assert!(success(&["--alpha", "catalog", "--schema"]).contains("prototype"));
    let dry_run = success(&[
        "catalog",
        "prototype",
        "--dry-run",
        "--json",
        "{}",
        "--alpha",
    ]);
    assert!(dry_run.contains("POST"), "{dry_run}");
    assert_eq!(
        success(&["catalog", "list", "--schema"]),
        success(&["--alpha", "catalog", "list", "--schema"]),
    );
}

#[tokio::test]
async fn only_opted_in_execution_sends_an_alpha_request() {
    use wiremock::{matchers, Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    Mock::given(matchers::method("POST"))
        .and(matchers::path("/items"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;
    let url = server.uri();
    tokio::task::spawn_blocking(move || {
        let args = ["catalog", "prototype", "--json", "{}", "--base-url", &url];
        let (status, output) = run(&args);
        assert_ne!(status, 0, "{output}");
        assert!(output.contains("fixture --alpha --help"), "{output}");
        success(&[args.as_slice(), &["--alpha"]].concat());
    })
    .await
    .unwrap();
    server.verify().await;
}

#[test]
fn spec_exports_keep_public_and_shared_definitions() {
    for flag in ["--spec", "--spec-raw"] {
        let default = success(&[flag]);
        let doc: serde_yaml::Value = serde_yaml::from_str(&default).unwrap();
        assert!(doc["paths"]["/items"]["get"].is_mapping());
        assert!(doc["paths"]["/items"]["post"].is_null());
        assert!(doc["paths"]["/items/beta"]["get"].is_mapping());
        assert!(doc["paths"]["/items/preview"]["get"].is_mapping());
        assert!(doc["x-fern-groups"]["catalog"].is_mapping());
        assert!(doc["x-fern-groups"]["workshop"].is_null());
        assert!(!default.contains("Workshop"));
        assert!(!default.contains("Prototype"));
        for name in ["Shared", "Node", "Special", "Standalone"] {
            assert!(doc["components"]["schemas"][name].is_mapping(), "{default}");
        }

        let alpha = success(&["--alpha", flag]);
        assert_eq!(alpha, SPEC);
    }
}

#[test]
fn raw_export_cannot_bypass_availability_overrides() {
    let source = SPEC.replace("x-fern-availability: alpha", "x-fern-availability: beta");
    let overrides = "paths: {/items: {post: {x-fern-availability: alpha}}}";
    let app = || {
        CliApp::new("fixture")
            .alpha_mode()
            .binding(OpenApiBinding::new().spec_with_overrides(&source, overrides))
    };
    let (code, raw) = invoke(app(), &["fixture", "--spec-raw"]);
    assert_eq!(code, 0, "{raw}");
    let doc: serde_yaml::Value = serde_yaml::from_str(&raw).unwrap();
    assert!(doc["paths"]["/items"]["post"].is_null(), "{raw}");
    assert!(doc["paths"]["/prototype"]["get"].is_mapping(), "{raw}");
    let (code, raw) = invoke(app(), &["fixture", "--alpha", "--spec-raw"]);
    assert_eq!(code, 0, "{raw}");
    assert_eq!(raw, source);
}

#[test]
fn dynamic_completion_uses_flags_left_of_the_cursor() {
    // This binary name and its completion environment variable are unique
    // to this test, so parallel fixture invocations use their normal argv.
    let complete = |words: &[&str]| {
        let argv = ["fixture-complete-test", "--", "fixture-complete-test"];
        let (status, output) = invoke(
            CliApp::new(argv[0])
                .alpha_mode()
                .binding(OpenApiBinding::new().spec(SPEC)),
            &[&argv[..], words].concat(),
        );
        assert_eq!(status, 0, "{output}");
        output
    };
    std::env::set_var("FIXTURE_COMPLETE_TEST_COMPLETE", "fish");
    let root = complete(&[""]);
    let alpha_root = complete(&["--alpha", ""]);
    let group = complete(&["catalog", ""]);
    let alpha_group = complete(&["catalog", "--alpha", ""]);
    std::env::remove_var("FIXTURE_COMPLETE_TEST_COMPLETE");

    assert!(root.contains("catalog"), "{root}");
    assert!(!root.contains("workshop"), "{root}");
    assert!(alpha_root.contains("workshop"), "{alpha_root}");
    assert!(
        group.contains("beta-item") && group.contains("preview-item"),
        "{group}"
    );
    assert!(!group.contains("prototype"), "{group}");
    assert!(alpha_group.contains("prototype"), "{alpha_group}");
}

const FLAG_SPEC: &str = r#"
openapi: 3.0.3
info: {title: Flag fixture, version: '1'}
servers: [{url: 'http://127.0.0.1:1'}]
paths:
  /items:
    get:
      x-fern-sdk-group-name: [items]
      x-fern-sdk-method-name: list
      parameters:
        - {in: query, name: alpha, required: true, schema: {type: string}}
      responses:
        '204': {description: OK}
    post:
      x-fern-sdk-group-name: [items]
      x-fern-sdk-method-name: upload
      requestBody:
        content:
          multipart/form-data:
            schema:
              type: object
              required: [alpha]
              properties:
                alpha: {type: string}
      responses:
        '204': {description: OK}
"#;

fn flag_fixture(alpha_mode: bool, args: &[&str]) -> Value {
    let mut app = CliApp::new("fixture").binding(OpenApiBinding::new().spec(FLAG_SPEC));
    if alpha_mode {
        app = app.alpha_mode();
    }
    let (status, output) = invoke(app, &[&["fixture"], args].concat());
    assert_eq!(status, 0, "{output}");
    serde_json::from_str(&output).unwrap()
}

#[test]
fn query_alpha_flag_is_reserved_only_by_opted_in_apps() {
    let alpha = flag_fixture(true, &["items", "list", "--schema"]);
    assert_eq!(
        alpha["input"]["properties"]["alpha"]["flag"],
        "--alpha-param"
    );
    let dry = flag_fixture(
        true,
        &[
            "--alpha",
            "items",
            "list",
            "--alpha-param",
            "chosen",
            "--dry-run",
        ],
    );
    assert_eq!(
        dry["query_params"],
        serde_json::json!([["alpha", "chosen"]])
    );

    // Run a second app on the same thread to catch a leaked reservation.
    let plain = flag_fixture(false, &["items", "list", "--schema"]);
    assert_eq!(plain["input"]["properties"]["alpha"]["flag"], "--alpha");
    let scoped = flag_fixture(false, &["items", "list", "--alpha", "chosen", "--schema"]);
    assert_eq!(scoped, plain);
    let dry = flag_fixture(false, &["items", "list", "--alpha", "chosen", "--dry-run"]);
    assert_eq!(
        dry["query_params"],
        serde_json::json!([["alpha", "chosen"]])
    );
}

#[test]
fn multipart_alpha_flag_stays_available_without_alpha_mode() {
    let alpha = flag_fixture(true, &["--alpha", "items", "upload", "--schema"]);
    assert!(alpha["input"]["properties"]["alpha"]["flag"].is_null());

    let dry = flag_fixture(
        true,
        &[
            "items",
            "upload",
            "--params",
            r#"{"alpha":"chosen"}"#,
            "--dry-run",
        ],
    );
    assert_eq!(dry["query_params"], serde_json::json!([]));
    assert_eq!(dry["multipart_form_data"][0]["name"], "alpha");
    assert_eq!(dry["multipart_form_data"][0]["value"], "chosen");

    let plain = flag_fixture(false, &["items", "upload", "--schema"]);
    assert_eq!(plain["input"]["properties"]["alpha"]["flag"], "--alpha");
    let dry = flag_fixture(
        false,
        &["items", "upload", "--alpha", "chosen", "--dry-run"],
    );
    assert_eq!(dry["multipart_form_data"][0]["name"], "alpha");
    assert_eq!(dry["multipart_form_data"][0]["value"], "chosen");
}
