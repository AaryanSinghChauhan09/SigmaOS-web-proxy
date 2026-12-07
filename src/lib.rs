//! SigmaOS web proxy manager.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum ProxyError {
    InvalidRule(String),
}
impl fmt::Display for ProxyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRule(e) => write!(f, "invalid rule: {e}"),
        }
    }
}
impl std::error::Error for ProxyError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProxyRule {
    pub id: String,
    pub domain: String,
    pub action: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProxyConfig {
    pub enabled: bool,
    pub port: u16,
    pub rules: BTreeMap<String, ProxyRule>,
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl ProxyConfig {
    pub fn new() -> Self {
        Self {
            enabled: true,
            port: 8080,
            rules: BTreeMap::new(),
        }
    }
    pub fn add_rule(&mut self, rule: ProxyRule) -> Result<(), ProxyError> {
        if rule.domain.is_empty() {
            return Err(ProxyError::InvalidRule("domain empty".into()));
        }
        self.rules.insert(rule.id.clone(), rule);
        Ok(())
    }
    pub fn list_rules(&self) -> Vec<&ProxyRule> {
        self.rules.values().collect()
    }
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_rule() {
        let mut cfg = ProxyConfig::new();
        cfg.add_rule(ProxyRule {
            id: "1".to_string(),
            domain: "example.com".to_string(),
            action: "allow".to_string(),
        })
        .unwrap();
        assert_eq!(cfg.list_rules().len(), 1);
    }
}
