use std::{env, error::Error, fs::File, io::Read, process::ExitCode};

use mockmee_sdk::{MAX_RECEIPT_BYTES, MockmeeClient, parse_testnet_invoice, verify};

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [command, file, flag, key] if command == "verify" && flag == "--public-key" => {
            let mut bytes = Vec::new();
            File::open(file)?
                .take((MAX_RECEIPT_BYTES + 1) as u64)
                .read_to_end(&mut bytes)?;
            let receipt = verify(&bytes, key)?;
            println!("Verified issuer signature for {}", receipt.body.id);
            println!("SHA-256 {}", receipt.sha256);
        }
        [command, origin, id, flag, key] if command == "fetch" && flag == "--public-key" => {
            let token = env::var("MOCKMEE_ORDER_TOKEN")?;
            let bytes = MockmeeClient::new(origin)?.fetch_receipt(id, &token, key)?;
            print!("{}", String::from_utf8(bytes)?);
        }
        [command, uri] if command == "check-payment-uri" => {
            let payment = parse_testnet_invoice(uri)?;
            println!("{} zatoshi to {} on Zcash testnet", payment.amount_zat, payment.address);
        }
        _ => return Err("Usage: mockmee verify FILE --public-key HEX\n       mockmee fetch ORIGIN ORDER_ID --public-key HEX\n       mockmee check-payment-uri URI".into()),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
