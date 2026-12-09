# AI Setup Guide (Optional)

`reunote` works 100% offline with no network requests. If you want to enable optional AI features (text rewriting, translation, canvas layout, mind maps, side-panel chat, or handwriting/image OCR), you can configure your own API key.

## Supported Protocols

1. **OpenAI-compatible** (`/v1/chat/completions`) — includes presets for OpenAI, DeepSeek, Qwen, Kimi, Zhipu GLM, SiliconFlow, OpenRouter, Ollama (local), and LM Studio (local).
2. **Anthropic Messages** (`/v1/messages`).

## Configuration Steps

1. Open **Settings → AI service** in `reunote`.
2. Choose a preset or enter your **Endpoint**, **API key**, and **Model** name.
3. (Optional) Tick **"this model can read images"** if you want to use handwriting or image/PDF OCR with a multimodal model.
4. Click **Test connection** to verify connectivity.

## Privacy Note

- API keys and service profiles are stored only in your local SQLite database (`~/Library/Application Support/com.jinyanshao.reunote/reunote.db`).
- Requests are sent directly from the Rust backend (`src-tauri/src/ai.rs`) to the endpoint you configured, with no intermediary server.
