//! Save a copy of a Premiere project that an older Premiere agrees to open.
//!
//! Ported from our own OpenPremier, itself inspired by downgrade-premiere-prproj (MIT). Only the
//! serialization version of the root `Project` object changes: newer effects and schemas are not
//! translated.

use std::io::Write;

use super::graph::{decode, error};
use crate::Result;

const FORMAT: &str = "Premiere Pro project";
/// The class of the one object in the file that carries the project's serialization version.
const PROJECT_CLASS: &str = "62ad66dd-0dcd-42da-a660-6d8fbde94876";

/// The project version of `bytes` (gzip or plain XML) and where its digits are in the XML.
fn locate(xml: &str) -> Result<(u32, std::ops::Range<usize>)> {
    let doc = roxmltree::Document::parse_with_options(xml, roxmltree::ParsingOptions { nodes_limit: super::MAX_XML_NODES, ..Default::default() })
        .map_err(|e| error(FORMAT, e.to_string()))?;
    let root = doc.root_element();
    if !root.has_tag_name("PremiereData") {
        return Err(error(FORMAT, "this is not a Premiere project"));
    }
    let mut projects =
        root.children().filter(|n| n.has_tag_name("Project") && n.attribute("ClassID") == Some(PROJECT_CLASS) && n.attribute("ObjectID").is_some());
    let (Some(project), None) = (projects.next(), projects.next()) else {
        return Err(error(FORMAT, "expected exactly one project object in the file"));
    };
    let attribute = project.attribute_node("Version").ok_or_else(|| error(FORMAT, "the project has no version"))?;
    let version = attribute.value().parse().ok().filter(|v| *v > 0).ok_or_else(|| error(FORMAT, "the project version is not a number"))?;
    Ok((version, attribute.range_value()))
}

fn utf8(bytes: &[u8]) -> Result<String> {
    if bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]) {
        return Err(error(FORMAT, "UTF-16 projects cannot be rewritten"));
    }
    decode(bytes, FORMAT)
}

/// The serialization version a Premiere project was saved with.
pub fn project_version(bytes: &[u8]) -> Result<u32> {
    Ok(locate(&utf8(bytes)?)?.0)
}

/// A gzip copy of the project that declares version `target`, at most the version it has.
pub fn downgrade_project(bytes: &[u8], target: u32) -> Result<Vec<u8>> {
    let mut xml = utf8(bytes)?;
    let (version, digits) = locate(&xml)?;
    if target == 0 || target > version {
        return Err(error(FORMAT, format!("the target version must be between 1 and {version}")));
    }
    xml.replace_range(digits, &target.to_string());
    let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    gzip.write_all(xml.as_bytes()).and_then(|()| gzip.finish()).map_err(|e| error(FORMAT, e.to_string()))
}
