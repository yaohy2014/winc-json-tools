//! Integration tests for the Winc JSON Tools helper binary and manifest.

use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use winc_json_tools::{
    beautify, escape, indent_for_setting, is_valid, parse, uglify, unescape, validate, Number,
    Value,
};

fn run(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_winc-json-tools"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn helper");
    {
        let mut stdin = child.stdin.take().expect("helper stdin");
        if let Err(error) = stdin.write_all(input.as_bytes()) {
            // The helper exits immediately for an unknown operation, so on
            // some systems the pipe is already closed. Any other write error
            // is still a test failure; the command's output is asserted below.
            assert_eq!(
                error.kind(),
                std::io::ErrorKind::BrokenPipe,
                "write helper stdin: {error}"
            );
        }
    }
    child.wait_with_output().expect("wait for helper")
}

fn stdout_text(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8")
}

fn stderr_text(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is UTF-8")
}

fn read_plugin_file(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(name);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

fn read_repo_file(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join(name);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

fn read_binary_head(name: &str, count: usize) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("bin")
        .join(name);
    let mut file = std::fs::File::open(&path)
        .unwrap_or_else(|error| panic!("open {}: {error}", path.display()));
    let mut head = vec![0u8; count];
    let read = file
        .read(&mut head)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    head.truncate(read);
    head
}

fn member<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    let Value::Object(entries) = value else {
        return None;
    };
    entries
        .iter()
        .find(|(name, _)| name.to_text() == key)
        .map(|(_, value)| value)
}

fn field<'a>(value: &'a Value, key: &str) -> &'a Value {
    member(value, key).unwrap_or_else(|| panic!("missing field {key}"))
}

fn text(value: &Value) -> String {
    match value {
        Value::String(string) => string.to_text(),
        other => panic!("expected string, got {other:?}"),
    }
}

fn array(value: &Value) -> &[Value] {
    match value {
        Value::Array(items) => items,
        other => panic!("expected array, got {other:?}"),
    }
}

fn locale_map(text_: &str) -> Value {
    parse(text_).expect("locale file is JSON")
}

fn locale_string(locale: &Value, key: &str) -> String {
    text(field(locale, key))
}

fn locale_keys(locale: &Value) -> BTreeSet<String> {
    let Value::Object(entries) = locale else {
        panic!("locale is not an object");
    };
    entries.iter().map(|(key, _)| key.to_text()).collect()
}

fn collect_references(value: &Value, out: &mut BTreeSet<String>) {
    match value {
        Value::String(string) => {
            let text_ = string.to_text();
            if let Some(inner) = text_
                .strip_prefix('%')
                .and_then(|rest| rest.strip_suffix('%'))
            {
                let mut chars = inner.chars();
                let valid_start = chars.next().is_some_and(|ch| ch.is_ascii_alphabetic());
                let valid_rest =
                    chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'));
                if valid_start && valid_rest {
                    out.insert(inner.to_string());
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_references(item, out);
            }
        }
        Value::Object(entries) => {
            for (_, item) in entries {
                collect_references(item, out);
            }
        }
        _ => {}
    }
}

#[test]
fn is_valid_mirrors_the_reference_check() {
    assert!(is_valid("{}"));
    assert!(is_valid("[]"));
    assert!(is_valid("null"));
    assert!(is_valid(r#"{"a": 1}"#));
    assert!(!is_valid("true"));
    assert!(!is_valid("false"));
    assert!(!is_valid("123"));
    assert!(!is_valid("123456789012345678901234567890"));
    assert!(!is_valid(r#""text""#));
    assert!(!is_valid("{bad}"));
    assert!(!is_valid(""));
    assert!(!is_valid("   "));
}

#[test]
fn escape_only_escapes_valid_json_text_and_drops_outer_quotes() {
    assert_eq!(escape(r#"{"a": 1}"#), r#"{\"a\": 1}"#);
    assert_eq!(escape(r#"[1, "two"]"#), r#"[1, \"two\"]"#);
    assert_eq!(escape("null"), "null");
    assert_eq!(escape("not json"), "not json");
    assert_eq!(escape(r#""already a string""#), r#""already a string""#);
    assert_eq!(escape("123"), "123");
}

#[test]
fn unescape_adds_missing_quotes_and_keeps_invalid_text() {
    assert_eq!(unescape(r#"{\"a\": 1}"#), r#"{"a": 1}"#);
    assert_eq!(unescape(r#""a\nb""#), "a\nb");
    assert_eq!(unescape(r"line\nbreak"), "line\nbreak");
    assert_eq!(
        unescape(r#""{\"id\":9007199254740993}""#),
        r#"{"id":9007199254740993}"#
    );
    assert_eq!(unescape("plain text"), "plain text");
    assert_eq!(unescape(r"\x"), r"\x");
    assert_eq!(unescape("\""), "\"");
}

#[test]
fn beautify_formats_objects_and_arrays_with_gap() {
    assert_eq!(
        beautify(r#"{"a":1,"b":[1,2],"c":{"d":true}}"#, Some("  ")),
        "{\n  \"a\": 1,\n  \"b\": [\n    1,\n    2\n  ],\n  \"c\": {\n    \"d\": true\n  }\n}"
    );
    assert_eq!(
        beautify(r#"{"a":1,"b":[1,2]}"#, Some("    ")),
        "{\n    \"a\": 1,\n    \"b\": [\n        1,\n        2\n    ]\n}"
    );
    assert_eq!(beautify(r#"{"a":1}"#, Some("\t")), "{\n\t\"a\": 1\n}");
    // Same default as JSON.stringify(value, null, undefined): compact output.
    assert_eq!(beautify(r#"{"a": 1}"#, None), r#"{"a":1}"#);
    assert_eq!(beautify("{}", Some("  ")), "{}");
    assert_eq!(beautify("[]", Some("  ")), "[]");
    // Leading/trailing whitespace is dropped, like JSON.stringify.
    assert_eq!(beautify("  {\"a\": 1}\n", Some("  ")), "{\n  \"a\": 1\n}");
}

#[test]
fn beautify_and_uglify_leave_non_transformable_input_unchanged() {
    for input in [
        "not json",
        "{bad}",
        "[1,2,]",
        r#"{"a":1,}"#,
        "true",
        "123",
        r#""text""#,
        "",
    ] {
        assert_eq!(beautify(input, Some("  ")), input);
        assert_eq!(uglify(input), input);
    }
}

#[test]
fn uglify_removes_whitespace() {
    assert_eq!(
        uglify("{\n  \"a\": 1,\n  \"b\": [\n    1,\n    2\n  ]\n}"),
        r#"{"a":1,"b":[1,2]}"#
    );
    assert_eq!(uglify("{}"), "{}");
    assert_eq!(uglify("[]"), "[]");
    assert_eq!(uglify("null"), "null");
}

#[test]
fn formatters_preserve_number_tokens() {
    let input = r#"{"id":9007199254740993,"twenty":12345678901234567890,"decimal":1.2345678901234567890123,"n":123456789012345678901234567890}"#;
    assert_eq!(uglify(input), input);
    assert_eq!(beautify(input, None), input);
    assert_eq!(
        uglify(r#"{"a":1.0,"b":1e3,"c":-0,"d":1e21,"e":1e20,"f":0.00000012,"g":1e-7}"#),
        r#"{"a":1.0,"b":1e3,"c":-0,"d":1e21,"e":1e20,"f":0.00000012,"g":1e-7}"#
    );
    assert_eq!(
        beautify(r#"{"id":9007199254740993}"#, Some("  ")),
        "{\n  \"id\": 9007199254740993\n}"
    );
}

#[test]
fn formatters_preserve_string_tokens() {
    let input = r#"{"s":"a\"b\\c\n\t/","u":"中文 🚀","c":"\u0001","k\n":"v"}"#;
    assert_eq!(uglify(input), input);
    let special = format!("{{\"a\":\"{}\u{7f}\"}}", '\u{2028}');
    assert_eq!(uglify(&special), special);
    assert_eq!(
        uglify(r#"{"emoji":"\ud83d\ude00"}"#),
        r#"{"emoji":"\ud83d\ude00"}"#
    );
    assert_eq!(uglify(r#"{"a":"\ud800"}"#), r#"{"a":"\ud800"}"#);
}

#[test]
fn formatters_preserve_duplicate_keys_and_key_order() {
    assert_eq!(uglify(r#"{"a":1,"a":2}"#), r#"{"a":1,"a":2}"#);
    assert_eq!(uglify(r#"{"2":1,"1":2,"a":3}"#), r#"{"2":1,"1":2,"a":3}"#);
    assert_eq!(
        beautify(r#"{"2":1,"1":2,"a":3}"#, Some("  ")),
        "{\n  \"2\": 1,\n  \"1\": 2,\n  \"a\": 3\n}"
    );
}

#[test]
fn formatters_only_change_whitespace() {
    let input = r#"{"a":1,"2":"\ud800","a":2,"1":1.0}"#;
    assert_eq!(uglify(input), input);
    assert_eq!(
        beautify(input, Some("  ")),
        "{\n  \"a\": 1,\n  \"2\": \"\\ud800\",\n  \"a\": 2,\n  \"1\": 1.0\n}"
    );
}

#[test]
fn proto_key_is_kept_as_regular_data() {
    let input = r#"{"__proto__":{"polluted":true},"a":1}"#;
    assert_eq!(uglify(input), input);
    let value = parse(input).unwrap();
    let Value::Object(entries) = value else {
        panic!("object expected");
    };
    assert_eq!(entries[0].0.to_text(), "__proto__");
}

#[test]
fn json_grammar_is_strict_rfc_8259() {
    for input in [
        "01",
        r#"{"a":01}"#,
        ".5",
        "1.",
        "+1",
        "Infinity",
        r#"{"a":NaN}"#,
        r#"{"a":1,}"#,
        "[1,2,]",
        "// comment\n{\"a\":1}",
        "{\"a\":1} // trailing",
        "\u{feff}{}",
        "'text'",
        r#"{"a":1e309}"#,
    ] {
        assert!(!is_valid(input), "{input}");
        assert_eq!(beautify(input, Some("  ")), input, "{input}");
    }
}

#[test]
fn validate_reports_syntax_and_top_level_type() {
    assert!(validate(r#"{"a":1}"#).ok);
    assert_eq!(validate(r#"{"a":1}"#).message, "Valid JSON (object).");
    assert_eq!(validate("[1]").message, "Valid JSON (array).");
    assert_eq!(validate("null").message, "Valid JSON (null).");
    let number = validate("123");
    assert!(number.ok);
    assert!(number.message.contains("Only objects, arrays and null"));
    let invalid = validate("{\n  \"a\": 1,\n}");
    assert!(!invalid.ok);
    assert!(invalid.message.starts_with("Invalid JSON: "));
    assert!(invalid.message.contains("line "));
    assert!(invalid.message.contains("column "));
}

#[test]
fn indent_setting_values_map_to_gaps() {
    assert_eq!(indent_for_setting(Some("2")).as_deref(), Some("  "));
    assert_eq!(indent_for_setting(Some("4")).as_deref(), Some("    "));
    assert_eq!(indent_for_setting(Some("tab")).as_deref(), Some("\t"));
    assert_eq!(indent_for_setting(None), None);
    assert_eq!(indent_for_setting(Some("0")), None);
    assert_eq!(
        indent_for_setting(Some("20")).as_deref(),
        Some("          ")
    );
}

#[test]
fn cli_beautify_writes_only_the_result_to_stdout() {
    let result = run(&["beautify", "2"], r#"{"a":1}"#);
    assert_eq!(result.status.code(), Some(0));
    assert_eq!(stdout_text(&result), "{\n  \"a\": 1\n}");
    assert_eq!(stderr_text(&result), "");
}

#[test]
fn cli_accepts_manifest_indentation_choices() {
    assert_eq!(
        stdout_text(&run(&["beautify", "4"], r#"{"a":1}"#)),
        "{\n    \"a\": 1\n}"
    );
    assert_eq!(
        stdout_text(&run(&["beautify", "tab"], r#"{"a":1}"#)),
        "{\n\t\"a\": 1\n}"
    );
}

#[test]
fn cli_transforms_leave_invalid_input_unchanged_and_exit_zero() {
    for args in [
        vec!["beautify", "2"],
        vec!["uglify"],
        vec!["escape"],
        vec!["unescape"],
    ] {
        let result = run(&args, "not json");
        assert_eq!(result.status.code(), Some(0), "{args:?}");
        assert_eq!(stdout_text(&result), "not json", "{args:?}");
    }
}

#[test]
fn cli_escape_and_unescape_round_trip() {
    let source = r#"{"id":9007199254740993,"text":"a b"}"#;
    let escaped = run(&["escape"], source);
    assert_eq!(escaped.status.code(), Some(0));
    assert_eq!(
        stdout_text(&escaped),
        r#"{\"id\":9007199254740993,\"text\":\"a b\"}"#
    );
    let unescaped = run(&["unescape"], &stdout_text(&escaped));
    assert_eq!(unescaped.status.code(), Some(0));
    assert_eq!(stdout_text(&unescaped), source);
}

#[test]
fn cli_validate_exits_zero_for_valid_and_one_for_invalid() {
    let valid = run(&["validate"], r#"{"a":1}"#);
    assert_eq!(valid.status.code(), Some(0));
    assert!(stdout_text(&valid).starts_with("Valid JSON (object)."));
    assert_eq!(stderr_text(&valid), "");

    let primitive = run(&["validate"], "42");
    assert_eq!(primitive.status.code(), Some(0));
    assert!(stdout_text(&primitive).starts_with("Valid JSON (number)."));

    let invalid = run(&["validate"], r#"{"a":}"#);
    assert_eq!(invalid.status.code(), Some(1));
    assert_eq!(stdout_text(&invalid), "");
    assert!(stderr_text(&invalid).starts_with("Invalid JSON: "));
}

#[test]
fn cli_rejects_an_unknown_operation() {
    let result = run(&["unknown"], "{}");
    assert_eq!(result.status.code(), Some(2));
    assert_eq!(stdout_text(&result), "");
    assert!(stderr_text(&result).starts_with("json-tools: expected one of"));
}

#[test]
fn manifest_and_locales_are_consistent() {
    let manifest = parse(&read_plugin_file("plugin.json")).expect("manifest is JSON");
    let en = locale_map(&read_plugin_file("locales/en-US.json"));
    let zh = locale_map(&read_plugin_file("locales/zh-CN.json"));

    assert!(matches!(
        field(&manifest, "manifestVersion"),
        Value::Number(Number::Float(value)) if *value == 1.0
    ));
    assert_eq!(text(field(&manifest, "type")), "declarative");
    assert_eq!(text(field(&manifest, "id")), "yaohy2014.winc-json-tools");
    assert_eq!(text(field(&manifest, "license")), "MIT");
    assert_eq!(text(field(&manifest, "version")), "1.2.5");
    assert!(member(&manifest, "requires").is_none());

    let platforms: Vec<String> = array(field(&manifest, "platforms"))
        .iter()
        .map(text)
        .collect();
    assert_eq!(platforms, vec!["macos", "linux", "windows"]);

    let permissions = array(field(&manifest, "permissions"));
    let permission_commands: Vec<String> = permissions
        .iter()
        .map(|permission| {
            assert_eq!(text(field(permission, "kind")), "process");
            text(field(permission, "command"))
        })
        .collect();
    assert_eq!(
        permission_commands,
        vec![
            "${plugin:dir}/bin/winc-json-tools.exe".to_string(),
            "${plugin:dir}/bin/winc-json-tools-unix".to_string(),
        ]
    );

    let contributes = field(&manifest, "contributes");
    let settings = array(field(contributes, "settings"));
    assert_eq!(settings.len(), 1);
    assert_eq!(text(field(&settings[0], "key")), "indent");
    assert_eq!(text(field(&settings[0], "type")), "choice");
    assert_eq!(text(field(&settings[0], "default")), "2");
    let options: Vec<String> = array(field(&settings[0], "options"))
        .iter()
        .map(text)
        .collect();
    assert_eq!(options, vec!["2", "4", "tab"]);

    let commands = array(field(contributes, "commands"));
    let expected_ids = [
        "beautify",
        "uglify",
        "escape",
        "unescape",
        "validate",
        "beautify-selection",
        "uglify-selection",
        "escape-selection",
        "unescape-selection",
        "validate-selection",
    ];
    assert_eq!(commands.len(), expected_ids.len());
    for (command, expected_id) in commands.iter().zip(expected_ids) {
        assert_eq!(text(field(command, "id")), expected_id);
        let command_targets = field(command, "command");
        assert_eq!(
            text(field(command_targets, "windows")),
            "${plugin:dir}/bin/winc-json-tools.exe"
        );
        assert_eq!(
            text(field(command_targets, "macos")),
            "${plugin:dir}/bin/winc-json-tools-unix"
        );
        assert_eq!(
            text(field(command_targets, "linux")),
            "${plugin:dir}/bin/winc-json-tools-unix"
        );
        assert!(matches!(field(command, "shell"), Value::Bool(false)));
        assert_eq!(text(field(command, "in")), "background");
        let selection = expected_id.ends_with("-selection");
        assert_eq!(
            text(field(command, "stdin")),
            if selection { "selection" } else { "document" }
        );
        let args: Vec<String> = array(field(command, "args")).iter().map(text).collect();
        let operation = expected_id.trim_end_matches("-selection");
        if operation == "beautify" {
            assert_eq!(
                args,
                vec!["beautify".to_string(), "${setting:indent}".to_string()]
            );
        } else {
            assert_eq!(args, vec![operation.to_string()]);
        }
        if operation == "validate" {
            let output = field(command, "output");
            assert_eq!(text(field(output, "to")), "notify");
            assert!(matches!(field(output, "title"), Value::Bool(false)));
        } else {
            let expected_output = if selection {
                "replaceSelectionAndKeep"
            } else {
                "replaceDocument"
            };
            assert_eq!(text(field(command, "output")), expected_output);
        }
    }

    assert_eq!(locale_string(&en, "plugin.name"), "Winc JSON Tools");
    assert_eq!(locale_string(&zh, "plugin.name"), "Winc JSON 工具");
    assert!(member(&en, "requires.node").is_none());
    assert!(member(&zh, "requires.node").is_none());
    assert_eq!(
        locale_string(&en, "command.beautify"),
        "winc-json: Beautify"
    );
    assert_eq!(locale_string(&en, "command.uglify"), "winc-json: Uglify");
    assert_eq!(locale_string(&en, "command.escape"), "winc-json: Escape");
    assert_eq!(
        locale_string(&en, "command.unescape"),
        "winc-json: Unescape"
    );
    assert_eq!(
        locale_string(&en, "command.validate"),
        "winc-json: Validate"
    );
    assert_eq!(
        locale_string(&en, "command.beautifySelection"),
        "winc-json: Beautify Selection"
    );
    assert_eq!(locale_string(&zh, "command.beautify"), "winc-json: 美化");
    assert_eq!(
        locale_string(&zh, "command.validateSelection"),
        "winc-json: 校验选区"
    );
    assert_eq!(locale_keys(&en), locale_keys(&zh));

    let mut references = BTreeSet::new();
    collect_references(&manifest, &mut references);
    assert!(!references.is_empty());
    let en_keys = locale_keys(&en);
    let zh_keys = locale_keys(&zh);
    for key in &references {
        assert!(en_keys.contains(key), "en-US is missing {key}");
        assert!(zh_keys.contains(key), "zh-CN is missing {key}");
    }

    let bin = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("bin");
    for name in [
        "winc-json-tools.exe",
        "winc-json-tools-unix",
        "winc-json-tools-linux-x64",
        "winc-json-tools-linux-arm64",
        "winc-json-tools-macos-x64",
        "winc-json-tools-macos-arm64",
    ] {
        assert!(bin.join(name).is_file(), "missing bin/{name}");
    }

    // Every platform command must point at a file that is actually shipped.
    for command in commands {
        for system in ["windows", "macos", "linux"] {
            let target = text(field(field(command, "command"), system));
            let relative = target
                .strip_prefix("${plugin:dir}/")
                .unwrap_or_else(|| panic!("command target is outside the plugin: {target}"));
            assert!(
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join(relative)
                    .is_file(),
                "missing command target {relative}"
            );
        }
    }

    // Windows x64 PE executable.
    assert_eq!(read_binary_head("winc-json-tools.exe", 2), b"MZ");

    // Linux ELF executables: 64-bit, x86-64 (62) and AArch64 (183).
    let elf_x64 = read_binary_head("winc-json-tools-linux-x64", 20);
    assert_eq!(&elf_x64[0..4], b"\x7fELF");
    assert_eq!(elf_x64[4], 2);
    assert_eq!(u16::from_le_bytes([elf_x64[18], elf_x64[19]]), 62);
    let elf_arm64 = read_binary_head("winc-json-tools-linux-arm64", 20);
    assert_eq!(&elf_arm64[0..4], b"\x7fELF");
    assert_eq!(elf_arm64[4], 2);
    assert_eq!(u16::from_le_bytes([elf_arm64[18], elf_arm64[19]]), 183);

    // macOS 64-bit Mach-O executables: x86-64 (0x01000007) and arm64 (0x0100000c).
    let macho_x64 = read_binary_head("winc-json-tools-macos-x64", 8);
    assert_eq!(&macho_x64[0..4], &[0xcf, 0xfa, 0xed, 0xfe]);
    assert_eq!(
        u32::from_le_bytes([macho_x64[4], macho_x64[5], macho_x64[6], macho_x64[7]]),
        0x0100_0007
    );
    let macho_arm64 = read_binary_head("winc-json-tools-macos-arm64", 8);
    assert_eq!(&macho_arm64[0..4], &[0xcf, 0xfa, 0xed, 0xfe]);
    assert_eq!(
        u32::from_le_bytes([
            macho_arm64[4],
            macho_arm64[5],
            macho_arm64[6],
            macho_arm64[7]
        ]),
        0x0100_000c
    );

    // Unix launcher that selects the bundled binary for the current system.
    let launcher = std::fs::read_to_string(bin.join("winc-json-tools-unix"))
        .expect("read launcher")
        .replace("\r\n", "\n");
    assert!(launcher.starts_with("#!/bin/sh\n"));
    for needle in [
        "uname -s",
        "uname -m",
        "winc-json-tools-$os-$arch",
        "exec \"$binary\" \"$@\"",
    ] {
        assert!(launcher.contains(needle), "launcher is missing {needle:?}");
    }
}

#[test]
fn version_license_and_changelog_stay_consistent() {
    let manifest = parse(&read_plugin_file("plugin.json")).expect("plugin manifest is JSON");
    let version = text(field(&manifest, "version"));
    let heading = format!("## {version}");
    let changelog = read_plugin_file("CHANGELOG.md");
    assert!(
        changelog.lines().any(|line| line.trim() == heading),
        "CHANGELOG.md has no {heading} section"
    );

    let license_id = text(field(&manifest, "license"));
    assert_eq!(license_id, "MIT");
    let license = read_plugin_file("LICENSE");
    assert!(license.starts_with("MIT License"));
    assert!(license.contains("Permission is hereby granted"));
    assert_eq!(
        read_repo_file("LICENSE"),
        license,
        "repository and plugin LICENSE files must match"
    );

    for readme in ["README.md", "README.zh-CN.md"] {
        let text_ = read_plugin_file(readme);
        assert!(
            text_.contains(&version),
            "{readme} does not mention version {version}"
        );
        assert!(
            text_.contains(&license_id),
            "{readme} does not mention {license_id}"
        );
    }
}
