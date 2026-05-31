use reqwest::blocking::Client;
use reqwest::header::USER_AGENT;
use std::error::Error;
use std::fs;
use std::path::PathBuf; // Убрал неиспользуемый Path
use tokenizers::tokenizer::Tokenizer;

pub struct AnalysisResult {
    pub words: usize,
    pub chars: usize,
    pub gpt_string: String,
    pub gemini_string: String,
    pub claude_string: String,
}

pub struct AICounter {
    gpt: Tokenizer,
    gemini: Tokenizer,
    claude: Tokenizer,
}

impl AICounter {
    pub fn new(folder_name: &str) -> Result<Self, Box<dyn Error>> {
        let exe_path = std::env::current_exe()?;
        let exe_dir = exe_path.parent().ok_or("Root dir not found")?;
        let tokenizers_dir = exe_dir.join(folder_name);

        if !tokenizers_dir.exists() {
            fs::create_dir_all(&tokenizers_dir)?;
        }

        // Ссылки на ваш GitHub RAW
        let gpt = Self::load_or_download(
            "GPT-4o",
            "https://raw.githubusercontent.com/cyberuser0x33/mrgfilesAiTokenizers/main/tokenizers/gpt.json",
            &tokenizers_dir.join("gpt.json"),
        )?;

        let gemini = Self::load_or_download(
            "Gemini",
            "https://raw.githubusercontent.com/cyberuser0x33/mrgfilesAiTokenizers/main/tokenizers/gemini.json",
            &tokenizers_dir.join("gemini.json"),
        )?;

        let claude = Self::load_or_download(
            "Claude",
            "https://raw.githubusercontent.com/cyberuser0x33/mrgfilesAiTokenizers/main/tokenizers/claude.json",
            &tokenizers_dir.join("claude.json"),
        )?;

        Ok(Self {
            gpt,
            gemini,
            claude,
        })
    }

    fn load_or_download(
        name: &str,
        url: &str,
        path: &PathBuf,
    ) -> Result<Tokenizer, Box<dyn Error>> {
        if !path.exists() {
            println!("Downloading tokenizer for {}...", name);

            let client = Client::builder().build()?;
            let response = client
                .get(url)
                .header(USER_AGENT, "rust-tokenizer-app/1.0")
                .send()?;

            // Сохраняем статус отдельно, чтобы не потерять его при чтении тела
            let status = response.status();

            if !status.is_success() {
                // response.text() поглощает response, поэтому вызываем его последним
                let err_text = response.text().unwrap_or_else(|_| "Unknown error".into());
                return Err(
                    format!("Ошибка сервера {}: {}. Ответ: {}", name, status, err_text).into(),
                );
            }

            // Если все ок, читаем байты
            let bytes = response.bytes()?;
            fs::write(path, bytes)?;
            println!("Successfully downloaded {}", name);
        }

        // Проверка самого файла JSON
        let t = Tokenizer::from_file(path).map_err(|e| {
            // Если файл битый, выведем что внутри, чтобы понять причину
            if let Ok(content) = fs::read_to_string(path) {
                println!("--- DEBUG INFO ---");
                println!(
                    "File {} content starts with: {}",
                    name,
                    content.chars().take(100).collect::<String>()
                );
                println!("------------------");
            }
            let _ = fs::remove_file(path);
            format!(
                "Dictionary error {}: {}. Файл был удален, попробуйте еще раз.",
                name, e
            )
        })?;

        Ok(t)
    }

    pub fn count_string(&self, text: &str) -> AnalysisResult {
        let words = text.split_whitespace().count();
        let chars = text.chars().count();

        // Используем результат или 0 в случае ошибки (безопаснее чем unwrap)
        let gpt_count = self
            .gpt
            .encode(text, true)
            .map(|e| e.get_ids().len())
            .unwrap_or(0);
        let gemini_count = self
            .gemini
            .encode(text, true)
            .map(|e| e.get_ids().len())
            .unwrap_or(0);
        let claude_count = self
            .claude
            .encode(text, true)
            .map(|e| e.get_ids().len())
            .unwrap_or(0);

        AnalysisResult {
            words,
            chars,
            gpt_string: format!("GPT-models: {}", gpt_count),
            gemini_string: format!("Gemini-models: {}", gemini_count),
            claude_string: format!("Claude-models: {}", claude_count),
        }
    }

    pub fn count_file(&self, file_path: &str) -> Result<AnalysisResult, Box<dyn Error>> {
        let content = fs::read_to_string(file_path)?;
        Ok(self.count_string(&content))
    }
}
