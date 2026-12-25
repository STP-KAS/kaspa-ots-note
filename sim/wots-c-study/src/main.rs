mod audit;
mod bench;
mod covenant;
mod forge;
mod pass5;
mod pass6;
mod pass7;
mod pass8;
mod pass9;
mod pass10;
mod pass13;
mod pass14;
mod pass15;
mod pass16;
mod pass17;
mod pass18;
mod pass19;
mod pass20;
mod pass21;
mod pass22;
mod pass23;
mod pass24;
mod pass25;
mod wave4;
mod wots;

fn main() {
    let arg = std::env::args().nth(1).unwrap_or_else(|| "all".to_string());
    match arg.as_str() {
        "audit" => audit::run_audit(),
        "bench" => bench::run_bench(),
        "forge" => forge::run_forge(),
        "covenant" => covenant::run_covenant(),
        "pass5" => pass5::run_pass5(),
        "pass6" => pass6::run_pass6(),
        "pass7" => pass7::run_pass7(),
        "pass8" => pass8::run_pass8(),
        "pass9" => pass9::run_pass9(),
        "pass10" => pass10::run_pass10(),
        "pass13" => pass13::run_pass13(),
        "pass14" => pass14::run_pass14(),
        "pass15" => pass15::run_pass15(),
        "pass16" => pass16::run_pass16(),
        "pass17" => pass17::run_pass17(),
        "pass18" => pass18::run_pass18(),
        "pass19" => pass19::run_pass19(),
        "pass20" => pass20::run_pass20(),
        "pass21" => pass21::run_pass21(),
        "pass22" => pass22::run_pass22(),
        "pass23" => pass23::run_pass23(),
        "pass24" => pass24::run_pass24(),
        "pass25" => pass25::run_pass25(),
        "wave4" => wave4::run_wave4(),
        "wave2" => {
            pass5::run_pass5();
            println!();
            pass6::run_pass6();
            println!();
            pass7::run_pass7();
            println!();
            pass8::run_pass8();
        }
        "all" => {
            audit::run_audit();
            println!();
            bench::run_bench();
            println!();
            forge::run_forge();
            println!();
            covenant::run_covenant();
        }
        other => panic!("unknown subcommand: {other}"),
    }
}
