//! `#[derive(Epp)]` 的运行时行为测试。
//!
//! 这些测试同时验证宏已与 `mir` 解耦——它们只依赖 `serde` / `serde_json`,
//! 完全在 `epp` crate 内独立运行。

use eplus::Epp;
use serde::Serialize;
use serde_json::json;

#[derive(Epp, Serialize)]
enum Status {
    #[el(label = "启用")]
    Active,
    #[el(label = "禁用")]
    Inactive,
    Unknown, // 未标注 label,应回退到变体名
}

#[test]
fn label_uses_annotation_or_falls_back_to_variant_name() {
    assert_eq!(Status::Active.label(), "启用");
    assert_eq!(Status::Inactive.label(), "禁用");
    assert_eq!(Status::Unknown.label(), "Unknown");
}

#[test]
fn from_label_roundtrips_and_rejects_unknown() {
    assert!(matches!(Status::from_label("启用"), Some(Status::Active)));
    assert!(matches!(Status::from_label("禁用"), Some(Status::Inactive)));
    assert!(matches!(Status::from_label("Unknown"), Some(Status::Unknown)));
    assert!(Status::from_label("不存在").is_none());
}

#[test]
fn label_value_list_has_expected_structure() {
    let list = Status::get_label_value_list();
    assert_eq!(
        list,
        vec![
            json!({"label": "启用", "value": "Active"}),
            json!({"label": "禁用", "value": "Inactive"}),
            json!({"label": "Unknown", "value": "Unknown"}),
        ]
    );
}
