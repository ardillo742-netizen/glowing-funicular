use std::{env, fs, process};

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "index.html".to_string());
    let result = (|| -> Result<(), String> {
        let text = fs::read_to_string(&path).map_err(|error| error.to_string())?;
        if text.contains("Content-Security-Policy") {
            println!("CSP already present in {path}");
            return Ok(());
        }
        let meta = r#"  <meta http-equiv="Content-Security-Policy" content="default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; media-src 'self' blob:; connect-src 'self' https: wss:; object-src 'none'; base-uri 'none'; form-action 'self'">
"#;
        let replacement = format!("<head>\n{meta}");
        let updated = text.replacen("<head>", &replacement, 1);
        if updated == text {
            return Err("missing <head>".to_string());
        }
        fs::write(&path, updated).map_err(|error| error.to_string())?;
        Ok(())
    })();
    if let Err(error) = result {
        eprintln!("fix_csp failed: {error}");
        process::exit(1);
    }
    println!("fix_csp applied to {path}");
}
