//! `eplus` 提供 `#[derive(Epp)]` 派生宏,为**无字段(unit)枚举**生成带标签的辅助方法,
//! 常用于 API 表单 / 下拉选择项的标签-值映射。
//!
//! # 用法
//!
//! ```ignore
//! use eplus::Epp;
//! use serde::Serialize;
//!
//! #[derive(Epp, Serialize)]
//! enum Status {
//!     #[el(label = "启用")]
//!     Active,
//!     #[el(label = "禁用")]
//!     Inactive,
//!     Unknown, // 未标注 label 时回退到变体名 "Unknown"
//! }
//! ```
//!
//! 生成三个方法:
//! - `label(&self) -> &'static str`:返回变体标签;
//! - `from_label(&str) -> Option<Self>`:由标签反查变体;
//! - `get_label_value_list() -> Vec<serde_json::Value>`:返回 `[{"label", "value"}]` 列表。
//!
//! # 约束
//! - 仅支持无字段(unit)枚举变体,带字段的变体会产生编译错误。
//! - `get_label_value_list` 要求枚举实现 [`serde::Serialize`],且使用该宏的 crate 需依赖 `serde_json`。

use darling::{FromDeriveInput, FromVariant};
use proc_macro::TokenStream;
use quote::quote;
use syn::{DeriveInput, parse_macro_input};

/// 用于解析变体上的 #[el(...)] 属性
#[derive(Debug, FromVariant)]
#[darling(attributes(el))]
struct EnumVariant {
    /// 变体的标识符
    ident: syn::Ident,

    /// label 属性
    #[darling(default)]
    label: Option<String>,

    /// 变体的字段形状,用于校验仅支持 unit 变体
    fields: darling::ast::Fields<darling::util::Ignored>,
}

/// 用于解析整个 enum 的派生输入
#[derive(Debug, FromDeriveInput)]
#[darling(attributes(el), supports(enum_any))]
struct EnumData {
    /// enum 的标识符
    ident: syn::Ident,

    /// enum 的泛型参数
    generics: syn::Generics,

    /// enum 的数据（变体列表）
    data: darling::ast::Data<EnumVariant, darling::util::Ignored>,
}

/// 为无字段枚举派生 `label` / `from_label` / `get_label_value_list` 方法。
///
/// 详见 crate 级文档。
#[proc_macro_derive(Epp, attributes(el))]
pub fn derive_enplus(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    // 使用 darling 解析输入
    let enum_plus = match EnumData::from_derive_input(&input) {
        Ok(v) => v,
        Err(e) => return TokenStream::from(e.write_errors()),
    };

    let enum_name = &enum_plus.ident;
    let (impl_generics, ty_generics, where_clause) = enum_plus.generics.split_for_impl();

    // 获取所有变体（supports(enum_any) 已保证这是 enum，不会 panic）
    let variants = enum_plus.data.take_enum().unwrap();

    // 校验:仅支持无字段(unit)变体，否则给出清晰的编译错误
    let mut errors = darling::Error::accumulator();
    for variant in &variants {
        if !variant.fields.is_unit() {
            errors.push(darling::Error::custom("Epp 仅支持无字段(unit)枚举变体").with_span(&variant.ident));
        }
    }
    if let Err(e) = errors.finish() {
        return TokenStream::from(e.write_errors());
    }

    // 生成 label 方法的匹配分支
    let label_arms: Vec<_> = variants
        .iter()
        .map(|variant| {
            let var_ident = &variant.ident;
            let binding = variant.ident.to_string();
            let label = variant.label.as_ref().unwrap_or(&binding);
            quote! {#enum_name::#var_ident => #label}
        })
        .collect();

    // 生成 from_label 方法的匹配分支
    let from_label_arms: Vec<_> = variants
        .iter()
        .map(|variant| {
            let binding = variant.ident.to_string();
            let label = variant.label.as_ref().unwrap_or(&binding);
            let var_ident = &variant.ident;
            quote! { #label => Some(#enum_name::#var_ident) }
        })
        .collect();

    // 生成所有变体的列表，用于迭代器
    let all_variants: Vec<_> = variants
        .iter()
        .map(|variant| {
            let var_ident = &variant.ident;
            quote! { #enum_name::#var_ident }
        })
        .collect();

    // 生成最终的实现
    let expanded = quote! {
        impl #impl_generics #enum_name #ty_generics #where_clause {

            /// 获取变体的标签
            pub fn label(&self) -> &'static str {
                match self {
                    #(#label_arms,)*
                }
            }

            /// 从字符串创建枚举实例
            pub fn from_label(value: &str) -> Option<Self> {
                match value {
                    #(#from_label_arms,)*
                    _ => None,
                }
            }

            /// 获取列表 `[{"label": "label", "value": "value"}]`
            pub fn get_label_value_list() -> ::std::vec::Vec<::serde_json::Value> {
                [#(#all_variants),*]
                    .into_iter()
                    .map(|s| ::serde_json::json!({"label": s.label(), "value": s}))
                    .collect()
            }
        }
    };

    TokenStream::from(expanded)
}
