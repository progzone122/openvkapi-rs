pub fn csv<I, T>(v: I) -> String
where
    I: IntoIterator<Item = T>,
    T: AsRef<str>,
{
    v.into_iter()
        .map(|x| x.as_ref().to_owned())
        .collect::<Vec<String>>()
        .join(",")
}