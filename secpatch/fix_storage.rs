use std::{env, fs, process};

const NEW_SAVE: &str = r#"async function saveSettings() {
  const raw = JSON.stringify({
    ...state.settings,
    primary: { ...state.settings.primary, key: '' },
    fallback: { ...state.settings.fallback, key: '' },
    tts: { ...state.settings.tts, key: '' },
    transcribe: { ...state.settings.transcribe, key: '' },
  });
  try { localStorage.setItem('byok.settings', raw); } catch (error) { }
}

"#;

const NEW_LOAD: &str = r#"async function loadSettings() {
  let raw = null;
  try { raw = localStorage.getItem('byok.settings'); } catch (error) { }
  if (!raw) return;
  try {
    const saved = JSON.parse(raw);
    state.settings = {
      ...state.settings,
      ...saved,
      primary: { ...state.settings.primary, ...saved.primary, ...BYOK_SLOTS.primary },
      fallback: { ...state.settings.fallback, ...saved.fallback, ...BYOK_SLOTS.fallback },
      tts: { ...state.settings.tts, ...saved.tts },
      transcribe: { ...state.settings.transcribe, ...saved.transcribe },
      video: { ...state.settings.video, ...saved.video },
    };
  } catch (error) { }
}

"#;

fn replace_block(text: &str, start: &str, end: &str, replacement: &str) -> Result<String, String> {
    let start_index = text.find(start).ok_or_else(|| format!("missing start marker: {start}"))?;
    let end_index = text[start_index..]
        .find(end)
        .ok_or_else(|| format!("missing end marker: {end}"))?
        + start_index;
    let mut output = String::with_capacity(text.len() + replacement.len());
    output.push_str(&text[..start_index]);
    output.push_str(replacement);
    output.push_str(&text[end_index..]);
    Ok(output)
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "index.html".to_string());
    let result = (|| -> Result<(), String> {
        let text = fs::read_to_string(&path).map_err(|error| error.to_string())?;
        let updated = replace_block(
            &text,
            "async function saveSettings() {",
            "async function loadSettings() {",
            NEW_SAVE,
        )?;
        let updated = replace_block(
            &updated,
            "async function loadSettings() {",
            "async function saveTutorials() {",
            NEW_LOAD,
        )?;
        fs::write(&path, updated).map_err(|error| error.to_string())?;
        Ok(())
    })();
    if let Err(error) = result {
        eprintln!("fix_storage failed: {error}");
        process::exit(1);
    }
    println!("fix_storage applied to {path}");
}
