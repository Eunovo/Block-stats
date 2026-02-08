use std::env;
use std::process;

use bitcoinkernel::{
    ChainType,
    ContextBuilder,
    ChainstateManagerBuilder,
    core::transaction::TransactionExt
};

const CHAIN: ChainType = ChainType::Mainnet;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage: {} <path_to_data_dir> <start_height>", args[0]);
        process::exit(1);
    }


    let context = ContextBuilder::new().chain_type(CHAIN).build().unwrap();
    let data_dir = args[1].clone();
    let start_height = args[2].clone().parse::<i32>().unwrap();
    let blocks_dir = format!("{}/blocks", data_dir);
    println!("Blocks dir: {}, Start Height: {}", blocks_dir, start_height);

    let chainman = ChainstateManagerBuilder::new(&context, &data_dir, &blocks_dir)
        .unwrap()
        .build()
        .unwrap();

    chainman.import_blocks().unwrap();
    let chain = chainman.active_chain();
    let tip_height = chain.height();
    let mut max_tx_count = 0;
    let mut tx_counts: Vec<usize> = vec![];
    let mut max_outputs_per_tx = 0;
    let mut tx_output_counts: Vec<usize> = vec![];
    let mut max_outputs_per_block = 0;
    let mut block_output_counts: Vec<usize> = vec![];

    for block_index in chain.iter() {
        if block_index.height() < start_height {
            continue;
        }
        if (block_index.height() - start_height) % 1000 == 0 {
            println!("Scanning block {} / {}", block_index.height(), tip_height);
        }

        let block = chainman.read_block_data(&block_index)
            .unwrap();

        let block_tx_count = block.transaction_count();
        max_tx_count = max_tx_count.max(block_tx_count);
        tx_counts.push(block_tx_count);

        let mut block_output_count = 0;
        for tx in block.transactions() {
            let tx_output_count = tx.output_count();
            tx_output_counts.push(tx_output_count);
            max_outputs_per_tx = max_outputs_per_tx.max(tx_output_count);
            block_output_count += tx_output_count;
        }

        max_outputs_per_block = max_outputs_per_block.max(block_output_count);
        block_output_counts.push(block_output_count);
    }

    let mean = |values: &Vec<usize>| -> f64 {
        return values.iter().sum::<usize>() as f64 / values.len() as f64;
    };
    let median = |mut values: Vec<usize>| -> f64 {
        values.sort();
        let mid = values.len() as f64 / 2 as f64;
        if values.len() % 2 == 0 {
            let low = values[mid.floor() as usize] as f64;
            let high = values[mid.ceil() as usize] as f64;
            return (low+high) / 2 as f64;
        }
        return values[mid.floor() as usize] as f64;
    };

    let tx_counts_mean = mean(&tx_counts);
    let tx_counts_median = median(tx_counts);
    let tx_output_counts_mean = mean(&tx_output_counts);
    let tx_output_counts_median = median(tx_output_counts);
    let block_output_counts_mean = mean(&block_output_counts);
    let block_output_counts_median = median(block_output_counts);

    println!("Tx Counts per Block Mean: {}", tx_counts_mean);
    println!("Tx Counts per Block Median: {}", tx_counts_median);
    println!("Tx Counts per Block Max: {}", max_tx_count);

    println!("Outputs per Tx Mean: {}", tx_output_counts_mean);
    println!("Outputs per Tx Median: {}", tx_output_counts_median);
    println!("Outputs per Tx Max: {}", max_outputs_per_tx);

    println!("Outputs per Block Mean: {}", block_output_counts_mean);
    println!("Outputs per Block Median: {}", block_output_counts_median);
    println!("Outputs per Block Max: {}", max_outputs_per_block);
}
