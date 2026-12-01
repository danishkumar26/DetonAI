//! Static analysis engine: hashing, file type detection, PE/ELF parsing,
//! strings extraction, entropy analysis, YARA scanning.

use sha2::{Digest, Sha256, Sha512};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

/// Result of static analysis of a file sample.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StaticAnalysisResult {
    pub sample_id: String,
    pub filename: String,
    pub size_bytes: u64,
    pub mime_type: Option<String>,
    pub file_type: String,
    pub sha256: String,
    pub sha512: String,
    pub entropy: f64,
    pub strings: Vec<String>,
    pub pe_info: Option<PeInfo>,
    pub elf_info: Option<ElfInfo>,
    pub yara_matches: Vec<YaraMatch>,
    pub suspicious_imports: Vec<String>,
    pub embedded_urls: Vec<String>,
    pub embedded_ips: Vec<String>,
    pub digital_signature: Option<SignatureInfo>,
}

/// PE (Portable Executable) file information.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PeInfo {
    pub machine: String,
    pub number_of_sections: u16,
    pub time_date_stamp: u32,
    pub characteristics: u16,
    pub sections: Vec<PeSection>,
    pub imports: Vec<String>,
    pub exports: Vec<String>,
}

/// PE section header information.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PeSection {
    pub name: String,
    pub virtual_size: u32,
    pub virtual_address: u32,
    pub size_of_raw_data: u32,
    pub pointer_to_raw_data: u32,
    pub entropy: f64,
}

/// ELF (Executable and Linkable Format) file information.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ElfInfo {
    pub machine: String,
    pub entry_point: u64,
    pub sections: Vec<ElfSection>,
    pub dynamic_symbols: Vec<String>,
}

/// ELF section information.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ElfSection {
    pub name: String,
    pub address: u64,
    pub offset: u64,
    pub size: u64,
    pub entropy: f64,
}

/// YARA rule match result.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct YaraMatch {
    pub rule_name: String,
    pub tags: Vec<String>,
    pub meta: HashMap<String, String>,
    pub strings: Vec<String>,
}

/// Digital signature information.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SignatureInfo {
    pub signed: bool,
    pub signer: Option<String>,
    pub valid: Option<bool>,
}

/// Static analyzer entry point.
pub struct StaticAnalyzer;

impl StaticAnalyzer {
    pub fn new() -> Self {
        Self
    }

    /// Analyze a file on disk and return static analysis results.
    pub fn analyze(&self, path: &Path, sample_id: &str) -> anyhow::Result<StaticAnalysisResult> {
        let data = fs::read(path)?;
        let metadata = fs::metadata(path)?;
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        let sha256 = compute_sha256(&data);
        let sha512 = compute_sha512(&data);
        let entropy = compute_entropy(&data);
        let file_type = identify_file_type(&data);
        let mime_type = identify_mime_type(&data);
        let strings = extract_strings(&data);
        let embedded_urls = extract_urls(&strings);
        let embedded_ips = extract_ips(&strings);

        let (pe_info, elf_info) = match file_type.as_str() {
            "PE" => {
                let pe = parse_pe(&data)?;
                (Some(pe), None)
            }
            "ELF" => {
                let elf = parse_elf(&data)?;
                (None, Some(elf))
            }
            _ => (None, None),
        };

        let suspicious_imports = pe_info
            .as_ref()
            .map(|p| p.imports.clone())
            .unwrap_or_default();

        let yara_matches = Vec::new(); // YARA integration point — see docs

        let digital_signature = Some(SignatureInfo {
            signed: false,
            signer: None,
            valid: None,
        });

        Ok(StaticAnalysisResult {
            sample_id: sample_id.to_string(),
            filename,
            size_bytes: metadata.len(),
            mime_type,
            file_type,
            sha256,
            sha512,
            entropy,
            strings,
            pe_info,
            elf_info,
            yara_matches,
            suspicious_imports,
            embedded_urls,
            embedded_ips,
            digital_signature,
        })
    }
}

impl Default for StaticAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

/// Compute SHA256 hash of data.
pub fn compute_sha256(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

/// Compute SHA512 hash of data.
pub fn compute_sha512(data: &[u8]) -> String {
    let mut hasher = Sha512::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

/// Compute Shannon entropy of data (0.0 to 8.0).
pub fn compute_entropy(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    let mut freq = [0u64; 256];
    for &byte in data {
        freq[byte as usize] += 1;
    }
    let len = data.len() as f64;
    let mut entropy = 0.0;
    for &count in &freq {
        if count > 0 {
            let p = count as f64 / len;
            entropy -= p * p.log2();
        }
    }
    entropy
}

/// Identify file type from magic bytes.
pub fn identify_file_type(data: &[u8]) -> String {
    if data.len() < 2 {
        return "unknown".to_string();
    }
    match (&data[0..2], data.get(0..4)) {
        (b"MZ", _) => "PE".to_string(),
        (b"\x7fELF", _) => "ELF".to_string(),
        (b"PK", Some(b"PK\x03\x04")) => "ZIP".to_string(),
        (b"\x89PNG", _) => "PNG".to_string(),
        (b"\xFF\xD8", _) => "JPEG".to_string(),
        (b"%PDF", _) => "PDF".to_string(),
        _ => {
            if is_text(data) {
                "text".to_string()
            } else {
                "binary".to_string()
            }
        }
    }
}

/// Identify MIME type from magic bytes.
pub fn identify_mime_type(data: &[u8]) -> Option<String> {
    match identify_file_type(data).as_str() {
        "PE" => Some("application/x-dosexec".to_string()),
        "ELF" => Some("application/x-executable".to_string()),
        "ZIP" => Some("application/zip".to_string()),
        "PNG" => Some("image/png".to_string()),
        "JPEG" => Some("image/jpeg".to_string()),
        "PDF" => Some("application/pdf".to_string()),
        "text" => Some("text/plain".to_string()),
        _ => None,
    }
}

/// Extract printable strings (minimum 4 characters).
pub fn extract_strings(data: &[u8]) -> Vec<String> {
    let mut strings = Vec::new();
    let mut current = Vec::new();

    for &byte in data {
        if (0x20..0x7E).contains(&byte) {
            current.push(byte);
        } else {
            if current.len() >= 4
                && let Ok(s) = String::from_utf8(current.clone())
            {
                strings.push(s);
            }
            current.clear();
        }
    }

    if current.len() >= 4
        && let Ok(s) = String::from_utf8(current)
    {
        strings.push(s);
    }

    strings
}

/// Extract URLs from strings.
pub fn extract_urls(strings: &[String]) -> Vec<String> {
    strings
        .iter()
        .filter(|s| s.starts_with("http://") || s.starts_with("https://"))
        .cloned()
        .collect()
}

/// Extract IP addresses from strings (simple pattern).
pub fn extract_ips(strings: &[String]) -> Vec<String> {
    use regex::Regex;
    let re = Regex::new(r"\b\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}\b").unwrap();
    strings
        .iter()
        .flat_map(|s| re.find_iter(s).map(|m| m.as_str().to_string()))
        .collect()
}

/// Check if data appears to be text.
fn is_text(data: &[u8]) -> bool {
    if data.is_empty() {
        return true;
    }
    let non_text_ratio = data
        .iter()
        .filter(|&&b| b < 0x09 || b > 0x0D && b < 0x20 || b > 0x7E)
        .count() as f64
        / data.len() as f64;
    non_text_ratio < 0.1
}

/// Parse PE file headers (basic).
fn parse_pe(data: &[u8]) -> anyhow::Result<PeInfo> {
    if data.len() < 64 {
        return Err(anyhow::anyhow!("file too small for PE"));
    }

    let pe_offset = u32::from_le_bytes([data[0x3C], data[0x3D], data[0x3E], data[0x3F]]) as usize;
    if pe_offset + 24 > data.len() {
        return Err(anyhow::anyhow!("invalid PE offset"));
    }

    let machine = u16::from_le_bytes([data[pe_offset + 4], data[pe_offset + 5]]);
    let machine_name = match machine {
        0x014c => "i386".to_string(),
        0x0200 => "ia64".to_string(),
        0x0166 => "mips".to_string(),
        0x0168 => "mips16".to_string(),
        0x0169 => "mips64".to_string(),
        0x01a2 => "sh4".to_string(),
        0x01c0 => "arm".to_string(),
        0x01c4 => "arm64".to_string(),
        0x01f0 => "powerpc".to_string(),
        0x8664 => "x64".to_string(),
        _ => format!("unknown(0x{machine:04x})"),
    };

    let number_of_sections = u16::from_le_bytes([data[pe_offset + 6], data[pe_offset + 7]]);
    let time_date_stamp = u32::from_le_bytes([
        data[pe_offset + 8],
        data[pe_offset + 9],
        data[pe_offset + 10],
        data[pe_offset + 11],
    ]);
    let characteristics = u16::from_le_bytes([data[pe_offset + 22], data[pe_offset + 23]]);

    let optional_header_offset = pe_offset + 24;
    let sections_offset = if optional_header_offset + 2 < data.len() {
        let magic = u16::from_le_bytes([
            data[optional_header_offset],
            data[optional_header_offset + 1],
        ]);
        let _ = magic;
        let size_of_optional_header =
            u16::from_le_bytes([data[pe_offset + 20], data[pe_offset + 21]]) as usize;
        pe_offset + 24 + size_of_optional_header
    } else {
        pe_offset + 24
    };

    let mut sections = Vec::new();
    for i in 0..number_of_sections as usize {
        let sec_offset = sections_offset + i * 40;
        if sec_offset + 40 > data.len() {
            break;
        }
        let name_bytes = &data[sec_offset..sec_offset + 8];
        let name = String::from_utf8_lossy(name_bytes)
            .trim_end_matches('\0')
            .to_string();
        let virtual_size = u32::from_le_bytes([
            data[sec_offset + 8],
            data[sec_offset + 9],
            data[sec_offset + 10],
            data[sec_offset + 11],
        ]);
        let virtual_address = u32::from_le_bytes([
            data[sec_offset + 12],
            data[sec_offset + 13],
            data[sec_offset + 14],
            data[sec_offset + 15],
        ]);
        let size_of_raw_data = u32::from_le_bytes([
            data[sec_offset + 16],
            data[sec_offset + 17],
            data[sec_offset + 18],
            data[sec_offset + 19],
        ]);
        let pointer_to_raw_data = u32::from_le_bytes([
            data[sec_offset + 20],
            data[sec_offset + 21],
            data[sec_offset + 22],
            data[sec_offset + 23],
        ]);

        let section_data = data
            .get(pointer_to_raw_data as usize..)
            .unwrap_or(&[])
            .get(..size_of_raw_data.min(4096) as usize)
            .unwrap_or(&[]);
        let section_entropy = compute_entropy(section_data);

        sections.push(PeSection {
            name,
            virtual_size,
            virtual_address,
            size_of_raw_data,
            pointer_to_raw_data,
            entropy: section_entropy,
        });
    }

    Ok(PeInfo {
        machine: machine_name,
        number_of_sections,
        time_date_stamp,
        characteristics,
        sections,
        imports: Vec::new(),
        exports: Vec::new(),
    })
}

/// Parse ELF file headers (basic).
fn parse_elf(data: &[u8]) -> anyhow::Result<ElfInfo> {
    if data.len() < 64 {
        return Err(anyhow::anyhow!("file too small for ELF"));
    }

    let ei_class = data[4];
    let entry_point = if ei_class == 2 {
        u64::from_le_bytes([
            data[24], data[25], data[26], data[27], data[28], data[29], data[30], data[31],
        ])
    } else {
        u32::from_le_bytes([data[24], data[25], data[26], data[27]]) as u64
    };

    let e_machine = u16::from_le_bytes([data[18], data[19]]);
    let machine_name = match e_machine {
        0x03 => "i386".to_string(),
        0x03e => "x86-64".to_string(),
        0x08 => "mips".to_string(),
        0x12 => "arm".to_string(),
        0xb7 => "aarch64".to_string(),
        _ => format!("unknown(0x{e_machine:04x})"),
    };

    let e_shnum = u16::from_le_bytes([data[0x3C], data[0x3D]]);
    let e_shoff = if ei_class == 2 {
        u64::from_le_bytes([
            data[0x28], data[0x29], data[0x2A], data[0x2B], data[0x2C], data[0x2D], data[0x2E],
            data[0x2F],
        ])
    } else {
        u32::from_le_bytes([data[0x28], data[0x29], data[0x2A], data[0x2B]]) as u64
    };

    let mut sections = Vec::new();
    for i in 0..e_shnum as usize {
        let sec_offset = e_shoff as usize + i * 64;
        if sec_offset + 64 > data.len() {
            break;
        }
        let name_offset = u32::from_le_bytes([
            data[sec_offset],
            data[sec_offset + 1],
            data[sec_offset + 2],
            data[sec_offset + 3],
        ]) as usize;
        let address = if ei_class == 2 {
            u64::from_le_bytes([
                data[sec_offset + 16],
                data[sec_offset + 17],
                data[sec_offset + 18],
                data[sec_offset + 19],
                data[sec_offset + 20],
                data[sec_offset + 21],
                data[sec_offset + 22],
                data[sec_offset + 23],
            ])
        } else {
            u32::from_le_bytes([
                data[sec_offset + 16],
                data[sec_offset + 17],
                data[sec_offset + 18],
                data[sec_offset + 19],
            ]) as u64
        };
        let offset = if ei_class == 2 {
            u64::from_le_bytes([
                data[sec_offset + 24],
                data[sec_offset + 25],
                data[sec_offset + 26],
                data[sec_offset + 27],
                data[sec_offset + 28],
                data[sec_offset + 29],
                data[sec_offset + 30],
                data[sec_offset + 31],
            ])
        } else {
            u32::from_le_bytes([
                data[sec_offset + 24],
                data[sec_offset + 25],
                data[sec_offset + 26],
                data[sec_offset + 27],
            ]) as u64
        };
        let size = if ei_class == 2 {
            u64::from_le_bytes([
                data[sec_offset + 32],
                data[sec_offset + 33],
                data[sec_offset + 34],
                data[sec_offset + 35],
                data[sec_offset + 36],
                data[sec_offset + 37],
                data[sec_offset + 38],
                data[sec_offset + 39],
            ])
        } else {
            u32::from_le_bytes([
                data[sec_offset + 32],
                data[sec_offset + 33],
                data[sec_offset + 34],
                data[sec_offset + 35],
            ]) as u64
        };

        let section_data = data
            .get(offset as usize..)
            .unwrap_or(&[])
            .get(..size.min(4096) as usize)
            .unwrap_or(&[]);
        let section_entropy = compute_entropy(section_data);

        sections.push(ElfSection {
            name: if name_offset < data.len() {
                data[name_offset..]
                    .iter()
                    .take_while(|&&b| b != 0)
                    .map(|&b| b as char)
                    .collect()
            } else {
                String::new()
            },
            address,
            offset,
            size,
            entropy: section_entropy,
        });
    }

    Ok(ElfInfo {
        machine: machine_name,
        entry_point,
        sections,
        dynamic_symbols: Vec::new(),
    })
}
