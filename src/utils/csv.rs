pub fn csv<I, T>(v: I) -> String
where
    I: IntoIterator<Item = T>,
    T: AsRef<str>,
{
    v.into_iter()
        .map(|f| f.as_ref().to_string())  // создаём String, владеющий данными
        .collect::<Vec<String>>()
        .join(",")
}
