# Privacy

The project collects no data and has no telemetry.

## Network endpoints
Every URL the program contacts is listed here and lives in `crates/net` (from M8). A test there will fail if a URL appears anywhere else in the code.

None yet: the current code makes no network calls.

Planned (from M12): the notch assistant sends questions, and a screenshot only when the user attaches one, to the one provider the user configures (Groq or an OpenAI-compatible endpoint). The key is sealed with DPAPI and only sent to that provider.
