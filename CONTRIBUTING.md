**English** · [Español](CONTRIBUTING.es.md)

# Contributing

1. Open an issue before a large change, to agree on the approach.
2. Work on a branch of your fork and send a small pull request with a single purpose.
3. Run the checks in the [README](README.md#checks). CI repeats the same ones.

## Criteria

- The logic lives in Rust. The interface asks for actions and shows results: it does not send paths, SQL or commands.
- External data (Steam, packages, chosen files) may be damaged or hostile. Return an explained error, never a panic.
- Code and identifiers in English. Comments explain decisions or risks, not what the code already says.
- All visible text goes in `apps/desktop/src/i18n`, in Spanish and in English.
- Test real risks with temporary folders and synthetic files. We are not after a coverage percentage.
- The documentation is in Spanish (`docs`) and in English (`docs/en`). If you change one, change the other. If you are not fluent in one of the two languages, say so in the pull request and we will help.
- A new Tauri permission or a new dependency needs a reason in the pull request.

## What is not accepted in the repository

Game files, material extracted from the game, third-party mods without authorisation, credentials, saves or personal paths. Use synthetic data in tests and issues.

Multiplayer is out of scope for GummiHub 1.0.

What you contribute is published under the [license of the project](LICENSE), GPL-3.0.
