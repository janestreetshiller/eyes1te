use eyes1te::model::{EVENT_SCHEMA_VERSION, WindowRecord, WindowsReport};

#[test]
fn window_report_roundtrips_schema_v1() {
    let report = WindowsReport {
        schema_version: EVENT_SCHEMA_VERSION,
        windows: vec![WindowRecord {
            window_id: 42,
            title: "Files".into(),
            application_name: "eyes1te".into(),
            bundle_identifier: "com.eyes1te.app".into(),
            pid: 64147,
            layer: 0,
            on_screen: true,
            width: 640.0,
            height: 72.0,
            x: 20.0,
            y: 20.0,
        }],
    };
    let encoded = serde_json::to_value(&report).expect("encode");
    assert_eq!(encoded["schema_version"], 1);
    assert_eq!(encoded["windows"][0]["window_id"], 42);
    assert_eq!(encoded["windows"][0]["bundle_identifier"], "com.eyes1te.app");
    let decoded: WindowsReport = serde_json::from_value(encoded).expect("decode");
    assert_eq!(decoded, report);
}
