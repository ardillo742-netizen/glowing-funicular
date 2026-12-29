use std::{env, fs, process};

const NEW_READ_STREAM: &str = r#"async function readStream(response, onToken) {
  const reader = response.body.getReader();
  const decoder = new TextDecoder();
  const toolCalls = new Map();
  const maxBytes = 1024 * 1024;
  let buffer = '';
  let text = '';
  let totalBytes = 0;

  const processLine = (line) => {
    const trimmed = line.trim();
    if (!trimmed.startsWith('data:')) return;
    const data = trimmed.slice(5).trim();
    if (!data || data === '[DONE]') return;
    try {
      const json = JSON.parse(data);
      const choice = json.choices?.[0];
      if (!choice) return;
      const token = choice.delta?.content || '';
      if (token) {
        text += token;
        onToken(token, text);
      }
      for (const toolCall of choice.delta?.tool_calls || []) {
        const index = toolCall.index ?? 0;
        const existing = toolCalls.get(index) || {
          id: '',
          type: 'function',
          function: { name: '', arguments: '' },
        };
        if (toolCall.id) existing.id = toolCall.id;
        if (!existing.id) existing.id = `call_${index}`;
        if (toolCall.function?.name) existing.function.name += toolCall.function.name;
        if (toolCall.function?.arguments) existing.function.arguments += toolCall.function.arguments;
        toolCalls.set(index, existing);
      }
    } catch (error) { }
  };

  const readWithTimeout = async () => {
    let timer;
    try {
      return await Promise.race([
        reader.read(),
        new Promise((_, reject) => {
          timer = setTimeout(() => reject(new Error('Stream idle timeout')), 30000);
        }),
      ]);
    } finally {
      clearTimeout(timer);
    }
  };

  try {
    while (true) {
      const { done, value } = await readWithTimeout();
      if (done) break;
      totalBytes += value.byteLength;
      if (totalBytes > maxBytes) {
        try { await reader.cancel(); } catch (error) { }
        throw new Error('Stream too large');
      }
      buffer += decoder.decode(value, { stream: true });
      const lines = buffer.split('\n');
      buffer = lines.pop();
      for (const line of lines) processLine(line);
    }
    if (buffer.trim()) processLine(buffer);
  } catch (error) {
    try { await reader.cancel(); } catch (ignored) { }
    throw error;
  } finally {
    reader.releaseLock();
  }

  const orderedCalls = [...toolCalls.entries()]
    .sort((a, b) => a[0] - b[0])
    .map((entry) => entry[1]);
  return { text, toolCalls: orderedCalls };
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
            "async function readStream(response, onToken) {",
            "async function streamChat(messages, onToken, onDone) {",
            NEW_READ_STREAM,
        )?;
        fs::write(&path, updated).map_err(|error| error.to_string())?;
        Ok(())
    })();
    if let Err(error) = result {
        eprintln!("fix_streaming failed: {error}");
        process::exit(1);
    }
    println!("fix_streaming applied to {path}");
}
