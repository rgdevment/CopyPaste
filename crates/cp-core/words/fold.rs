pub fn folded(word: &str) -> String {
    word.trim()
        .to_lowercase()
        .chars()
        .map(|one| match one {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' => 'u',
            other => other,
        })
        .collect()
}
