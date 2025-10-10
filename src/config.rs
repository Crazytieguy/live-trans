use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    anthropic_api_key: String,
}

pub struct AppConfig {
    cache_dir: PathBuf,
    anthropic_api_key: String,
}

impl AppConfig {
    pub fn load(cli_api_key: Option<String>) -> Result<Self> {
        let project_dirs = ProjectDirs::from("com", "live-trans", "live-trans")
            .context("Failed to determine config directory")?;

        let config_dir = project_dirs.config_dir().to_path_buf();
        let cache_dir = project_dirs.cache_dir().to_path_buf();

        fs::create_dir_all(&config_dir)?;
        fs::create_dir_all(&cache_dir)?;

        let config_file = config_dir.join("config.json");

        let anthropic_api_key = if let Some(key) = cli_api_key {
            Self::save_api_key(&config_file, &key)?;
            key
        } else if config_file.exists() {
            let contents = fs::read_to_string(&config_file)?;
            let config: Config = serde_json::from_str(&contents)?;
            config.anthropic_api_key
        } else {
            Self::prompt_for_api_key(&config_file)?
        };

        Ok(AppConfig {
            cache_dir,
            anthropic_api_key,
        })
    }

    fn save_api_key(config_file: &PathBuf, api_key: &str) -> Result<()> {
        let config = Config {
            anthropic_api_key: api_key.to_string(),
        };
        let json = serde_json::to_string_pretty(&config)?;
        fs::write(config_file, json)?;
        Ok(())
    }

    pub fn reprompt_api_key(&mut self) -> Result<()> {
        let project_dirs = ProjectDirs::from("com", "live-trans", "live-trans")
            .context("Failed to determine config directory")?;
        let config_file = project_dirs.config_dir().join("config.json");

        println!("\n⚠️  Current API key appears to be invalid");
        self.anthropic_api_key = Self::prompt_for_api_key(&config_file)?;
        Ok(())
    }

    fn prompt_for_api_key(config_file: &PathBuf) -> Result<String> {
        println!("\n🔑 Anthropic API Key Required");
        println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
        println!("Get your API key at: https://console.anthropic.com/");
        println!();
        print!("Please enter your Anthropic API key: ");
        std::io::stdout().flush()?;

        let mut api_key = String::new();
        std::io::stdin().read_line(&mut api_key)?;
        let api_key = api_key.trim().to_string();

        if api_key.is_empty() {
            anyhow::bail!("API key cannot be empty");
        }

        Self::save_api_key(config_file, &api_key)?;
        println!("✓ API key saved to config file\n");

        Ok(api_key)
    }

    pub fn anthropic_api_key(&self) -> &str {
        &self.anthropic_api_key
    }

    pub fn cache_dir(&self) -> &std::path::Path {
        &self.cache_dir
    }
}
