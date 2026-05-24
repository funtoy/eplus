# eplus

`eplus` 提供 `#[derive(Epp)]` 派生宏,为**无字段(unit)枚举**生成带标签的辅助方法,
常用于 API 表单 / 下拉选择项的标签-值映射。
# 用法
```ignore
use eplus::Epp;
use serde::Serialize;
#[derive(Epp, Serialize)]
enum Status {
    #[el(label = "启用")]
    Active,
    #[el(label = "禁用")]
    Inactive,
    Unknown, // 未标注 label 时回退到变体名 "Unknown"
}
```
生成三个方法:
- `label(&self) -> &'static str`:返回变体标签;
- `from_label(&str) -> Option<Self>`:由标签反查变体;
- `get_label_value_list() -> Vec<serde_json::Value>`:返回 `[{"label", "value"}]` 列表。
# 约束
- 仅支持无字段(unit)枚举变体,带字段的变体会产生编译错误。
- `get_label_value_list` 要求枚举实现 [`serde::Serialize`],且使用该宏的 crate 需依赖 `serde_json`。
