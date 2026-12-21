use seekstorm::prelude::*;

use std::env;
use std::error::Error;
use std::io::BufRead;
use std::path::Path;
use std::time::Instant;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let start_time = Instant::now();

    let args: Vec<String> = env::args().collect();
    let index_path = &Path::new(&args[1]);

    // create schema
    let schema = vec![
        SchemaField::new("text")
            .store(false)
            .index_lexical(true)
            .longest(true),
        SchemaField::new("id").store(false).index_lexical(false),
    ];

    // create index
    let index_config = IndexConfig {
        id: 0,
        name: "test_index".to_string(),
        lexical_similarity: LexicalSimilarity::Bm25f,
        tokenizer: TokenizerType::AsciiAlphabetic,
        access_type: AccessType::Mmap,
        segment_number_bits: 11,
        ngram_indexing: NgramSet::SingleTerm as u8
            | NgramSet::NgramFF as u8
            | NgramSet::NgramFR as u8
            | NgramSet::NgramRF as u8
            | NgramSet::NgramFFF as u8,
        parallel_search: ParallelSearch::Adaptive,
        ..Default::default()
    };

    let index_arc = create_index(index_path, index_config, &schema, &[])
        // set force_shard_number manually to the number of physical cores, if benchmark is running within WSL or other Virtualized environments that do not correctly detect the number of physical cores.
        //.force_shard_number(14)
        .mute(true)
        .await
        .expect("Failed to create index");

    // index documents
    let mut i = 0;
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let index_arc_clone = index_arc.clone();
        let line = line.unwrap_or("".to_string());
        if line.trim().is_empty() {
            continue;
        }
        i += 1;
        if i % 100_000 == 0 {
            println!("{}", i);
        }
        let document: Document = serde_json::from_str(&line).unwrap();
        index_arc_clone
            .index_document(document, FileType::None)
            .await;
    }

    // commit
    index_arc.commit().await;

    let elapsed_time = start_time.elapsed().as_nanos();
    println!("Indexing time: {} seconds", elapsed_time / 1_000_000_000);

    Ok(())
}
