use seekstorm::commit::Commit;
use seekstorm::index::{
    create_index, AccessType, Document, IndexDocument, IndexMetaObject, SimilarityType,
    TokenizerType, FileType, NgramSet, StemmerType, StopwordType, FrequentwordType
};

use std::env;
use std::error::Error;
use std::io::BufRead;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::RwLock;
use std::time::Instant;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {

    let start_time = Instant::now();

    let args: Vec<String> = env::args().collect();
    let index_path = &Path::new(&args[1]);

    // create schema
    let schema_json = r#"
    [{"field":"text","field_type":"Text","stored":false,"indexed":true},
    {"field":"id","field_type":"Text","stored":false,"indexed":false}]"#;
    let schema = serde_json::from_str(schema_json).unwrap();

    // create index
    let meta = IndexMetaObject {
        id: 0,
        name: "test_index".to_string(),
        similarity: SimilarityType::Bm25f,
        tokenizer: TokenizerType::AsciiAlphabetic,
        access_type: AccessType::Mmap,

        stemmer: StemmerType::None,
        stop_words: StopwordType::None,
        frequent_words:FrequentwordType::English,

        ngram_indexing:NgramSet::NgramFF as u8 | NgramSet::NgramFFF as u8,
        //ngram_indexing:NgramSet::SingleTerm as u8 | NgramSet::NgramFF as u8 | NgramSet::NgramFR as u8 | NgramSet::NgramRF as u8 | NgramSet::NgramFFF as u8,
    };
    let serialize_schema = true;
    let segment_number_bits1 = 11;
    let synonyms=Vec::new();
    let index = create_index(
        index_path,
        meta,
        &schema,
        serialize_schema,
        &synonyms,
        segment_number_bits1,
        true,
    )
    .expect("Failed to create index");

    let index_arc = Arc::new(RwLock::new(index));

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
        index_arc_clone.index_document(document,FileType::None).await;
    }

    // commit
    index_arc.commit().await;

    let elapsed_time = start_time.elapsed().as_nanos();
    println!("Elapsed time: {} seconds", elapsed_time / 1_000_000_000);

    Ok(())
}
