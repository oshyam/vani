# Privacy

- Dictation audio is processed locally after the TinyASR model is installed.
- Raw audio is not stored.
- Transcripts stay in a local SQLite database and can be deleted.
- There is no account, telemetry, or cloud speech API.
- Network access is used for the one-time TinyASR download from [https://huggingface.co/TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR), and for later model downloads the user requests.
- The frontend cannot read arbitrary files or run shell commands.
