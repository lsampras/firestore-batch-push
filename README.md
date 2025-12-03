# GCP Firestore Batch Push

This binary uploads a JSON array of records into a Firestore collection while showing progress in the console.

## Building

```bash
cargo build --release
```

## Usage

```bash
cargo run -- <flags>
```

All flags are required:

- `-i`, `--input-file <PATH>` — path to the JSON file containing an array of objects that should be uploaded. Each object is converted to a `HashMap<String, String>` before being sent to Firestore.
- `-d`, `--database <DATABASE_ID>` — Firestore database ID (for most cases you can pass `"(default)"`).
- `-c`, `--collection <COLLECTION_NAME>` — target collection to insert each document into.
- `-p`, `--project <PROJECT_ID>` — Firebase/GCP project ID that owns the target Firestore instance.

### Example

```bash
cargo run -- \
  -i ./data/records.json \
  -d "(default)" \
  -c collection_name \
  -p google-project-id
```

## Testing

```bash
cargo test
```
