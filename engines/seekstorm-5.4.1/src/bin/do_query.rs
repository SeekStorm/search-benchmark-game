use seekstorm::prelude::*;

use std::env;
use std::error::Error;
use std::io::BufRead;
use std::path::Path;
use std::time::Duration;

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

//#[tokio::main(flavor = "multi_thread", worker_threads = 20)]
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let args: Vec<String> = env::args().collect();

    // open index
    let index_arc = open_index(Path::new(&args[1])).await.unwrap();
    //set physical_cores manually `physical_cores:Some(14)`, if benchmark is running within WSL or other Virtualized environments that do not correctly detect the number of physical cores.
    set_spin_config(SpinConfig { spin_window: Duration::from_micros(2000), ..Default::default()});
    let stdin = std::io::stdin();

    for line_res in stdin.lock().lines() {
        let line = line_res?;
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(
            fields.len(),
            2,
            "Expected a line in the format <COMMAND> query."
        );
        let command = fields[0];
        let query = fields[1];
        let count = match command {
            "COUNT" => {
                let result_list = index_arc
                    .search(SearchRequest {
                        query_string: query,
                        length: 1,
                        query_type_default: QueryType::Union,
                        search_mode: SearchMode::Lexical,
                        result_type: ResultType::Count,
                        query_rewriting: QueryRewriting::SearchOnly,
                        return_documents: None,
                        ..Default::default()
                    })
                    .await;
                result_list.count_total
            }

            "TOP_10" => {
                let result_list = index_arc
                    .search(SearchRequest {
                        query_string: query,
                        length: 10,
                        query_type_default: QueryType::Union,
                        search_mode: SearchMode::Lexical,
                        result_type: ResultType::Topk,
                        query_rewriting: QueryRewriting::SearchOnly,
                        return_documents: None,
                        ..Default::default()
                    })
                    .await;
                let _top_k = result_list.results;
                1
            }
            "TOP_100" => {
                let result_list = index_arc
                    .search(SearchRequest {
                        query_string: query,
                        length: 100,
                        query_type_default: QueryType::Union,
                        search_mode: SearchMode::Lexical,
                        result_type: ResultType::Topk,
                        query_rewriting: QueryRewriting::SearchOnly,
                        return_documents: None,
                        ..Default::default()
                    })
                    .await;
                let _top_k = result_list.results;
                1
            }
            "TOP_1000" => {
                let result_list = index_arc
                    .search(SearchRequest {
                        query_string: query,
                        length: 1000,
                        query_type_default: QueryType::Union,
                        search_mode: SearchMode::Lexical,
                        result_type: ResultType::Topk,
                        query_rewriting: QueryRewriting::SearchOnly,
                        return_documents: None,
                        ..Default::default()
                    })
                    .await;
                let _top_k = result_list.results;
                1
            }
            "TOP_1_COUNT" => {
                let result_list = index_arc
                    .search(SearchRequest {
                        query_string: query,
                        length: 1,
                        query_type_default: QueryType::Union,
                        search_mode: SearchMode::Lexical,
                        result_type: ResultType::TopkCount,
                        query_rewriting: QueryRewriting::SearchOnly,
                        return_documents: None,
                        ..Default::default()
                    })
                    .await;
                let _top_k = result_list.results;
                result_list.count_total
            }
            "TOP_5_COUNT" => {
                let result_list = index_arc
                    .search(SearchRequest {
                        query_string: query,
                        length: 5,
                        query_type_default: QueryType::Union,
                        search_mode: SearchMode::Lexical,
                        result_type: ResultType::TopkCount,
                        query_rewriting: QueryRewriting::SearchOnly,
                        return_documents: None,
                        ..Default::default()
                    })
                    .await;
                let _top_k = result_list.results;
                result_list.count_total
            }
            "TOP_10_COUNT" => {
                let result_list = index_arc
                    .search(SearchRequest {
                        query_string: query,
                        length: 10,
                        query_type_default: QueryType::Union,
                        search_mode: SearchMode::Lexical,
                        result_type: ResultType::TopkCount,
                        query_rewriting: QueryRewriting::SearchOnly,
                        return_documents: None,
                        ..Default::default()
                    })
                    .await;
                let _top_k = result_list.results;
                result_list.count_total
            }
            "TOP_100_COUNT" => {
                let result_list = index_arc
                    .search(SearchRequest {
                        query_string: query,
                        length: 100,
                        query_type_default: QueryType::Union,
                        search_mode: SearchMode::Lexical,
                        result_type: ResultType::TopkCount,
                        query_rewriting: QueryRewriting::SearchOnly,
                        return_documents: None,
                        ..Default::default()
                    })
                    .await;
                let _top_k = result_list.results;
                result_list.count_total
            }
            "TOP_1000_COUNT" => {
                let result_list = index_arc
                    .search(SearchRequest {
                        query_string: query,
                        length: 1000,
                        query_type_default: QueryType::Union,
                        search_mode: SearchMode::Lexical,
                        result_type: ResultType::TopkCount,
                        query_rewriting: QueryRewriting::SearchOnly,
                        return_documents: None,
                        ..Default::default()
                    })
                    .await;
                let _top_k = result_list.results;
                result_list.count_total
            }
            _ => {
                println!("UNSUPPORTED");
                continue;
            }
        };
        println!("{}", count);
    }

    Ok(())
}
