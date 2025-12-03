// Example using the 'firestore' crate
use chrono;
use clap::Parser;
use firestore::*;
use indicatif::{ProgressBar, ProgressStyle};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::task::JoinSet;

#[derive(Parser)]
#[command(
    author,
    version,
    about = "Batch uploads a JSON array of documents into Firestore.",
    long_about = None
)]
struct Cli {
    /// Path to the JSON file that contains an array of records to upload.
    #[arg(short = 'i', long = "input-file", value_name = "PATH")]
    input_file: PathBuf,

    /// Firestore database ID (usually `'(default)'` for the default database).
    #[arg(short = 'd', long = "database")]
    database: String,

    /// Firestore collection to insert the documents into.
    #[arg(short = 'c', long = "collection")]
    collection: String,

    /// Firebase/GCP project ID owning the target Firestore instance.
    #[arg(short = 'p', long = "project")]
    project: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let cli = Cli::parse();

    let json_data = fs::read_to_string(&cli.input_file)?;
    let mut records: Vec<HashMap<String, String>> = serde_json::from_str(&json_data)?;
    println!(
        "Loaded {} records from {}",
        records.len(),
        cli.input_file.display()
    );

    // Initialize Firestore client (replace with your project ID)
    let db = FirestoreDb::with_options(FirestoreDbOptions {
        google_project_id: cli.project.clone(),
        database_id: cli.database.clone(),
        max_retries: 3,
        firebase_api_url: None,
    })
    .await?;
    let shared_db = Arc::new(db);
    let collection_name = cli.collection.clone();

    let mut set = JoinSet::new();

    // Initialize progress bar
    let pb = ProgressBar::new(records.len() as u64);
    let pb_style = ProgressStyle::default_bar()
        .template("[{elapsed_precise}] {percent:>3.0}% [{bar:40.cyan/blue}] {pos}/{len} ({eta})")?
        .progress_chars("#>-");
    pb.set_style(pb_style);
    for (index, row) in records.iter_mut().enumerate() {
        let inserted_at = chrono::Utc::now().to_rfc3339();
        row.insert("inserted_at".to_string(), inserted_at);
        let row_clone = row.clone();
        let local_shared_db = shared_db.clone();
        let pb_clone = pb.clone();
        let collection_clone = collection_name.clone();
        set.spawn(async move {
            match local_shared_db
                .fluent()
                .insert()
                .into(&collection_clone)
                .generate_document_id()
                .object(&row_clone)
                .execute::<HashMap<String, String>>()
                .await
            {
                Ok(_) => {
                    pb_clone.inc(1);
                    // println!("Uploaded Index: {index}");
                    Ok(())
                }
                Err(err) => {
                    eprintln!("Failed to upload row at {index} due to {err}");
                    pb_clone.inc(1);
                    Err(err)
                }
            }
        });
    }
    println!("Awaiting execution for all");
    let result = set.join_all().await;
    pb.finish_with_message("Upload complete");
    println!("All Executed");
    let error_count = result.iter().filter(|a| a.is_err()).count();
    let top_10_errors: Vec<_> = result
        .into_iter()
        .filter_map(|a| a.err())
        .take(10)
        .collect();
    println!("Finished with {error_count} errors.\nTop 10 Errors: {top_10_errors:?}");
    // println!("{as_vec:?}");

    Ok(())
}
