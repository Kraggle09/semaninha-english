use askama::Template;

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexTemplate {}

#[derive(Template)]
#[template(path = "collage.html")]
pub struct CollageTemplate<'a> {
    pub image_path: &'a str,
    pub alt_text: &'a [(&'a str, &'a str)],
    pub size: u8,
}

#[derive(Template)]
#[template(path = "exception.html")]
pub struct ExceptionTemplate<'a> {
    pub code: u16,
    pub description: &'a str,
    pub debug: Option<&'a str>,
}
