use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Face {
    pub name: String,
    pub mana_cost: String,
    pub type_line: String,
    pub oracle_text: String,
    pub power: Option<String>,
    pub toughness: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Card {
    pub layout: String,
    pub id: String,
    pub card_faces: Option<Vec<Face>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ProjectData {
    pub name: String,
    pub color_id: String,
    pub default: DefaultData,
    pub deck_list: Vec<CardData>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DefaultData {
    pub elements: Vec<Element>,
    pub face_list: Option<Vec<FaceData>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CardData {
    pub id: String,
    pub layout: String,
    pub face_list: Option<Vec<FaceData>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct FaceData {
    pub elements: Vec<Element>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Element {
    pub id: i32,
    pub frame: Frame,
    pub kind: ElementKind,
    pub shadow: Option<ShadowObj>,
    pub outline: Option<OutlineObj>,
    pub opacity: Option<f32>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Frame {
    pub size_x: Option<i32>,
    pub size_y: Option<i32>,
    pub pos_x: Option<i32>,
    pub pos_y: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize)]
pub enum ElementKind {
    Text(TextElement),
    Image(ImageElement),
    Shape(ShapeElement),
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TextElement {
    pub customcontent: Option<String>,
    pub font_size: i32,
    pub font_color: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ImageElement {
    pub image_path: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ShapeElement {
    pub color: Option<String>,
    pub mask_path: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct OutlineObj {
    pub size: Option<i32>,
    pub color: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ShadowObj {
    pub size: Option<i32>,
    pub strength: Option<i32>,
    pub angle: Option<i32>,
    pub spread: Option<i32>,
    pub color: Option<String>,
}
