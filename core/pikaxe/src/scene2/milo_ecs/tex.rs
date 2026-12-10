use bevy_ecs::prelude::*;
use crate::texture::Bitmap;
use pikaxe_derive::{autotrait, milo};
use super::{Object, ObjectComponent};

#[derive(Default, Clone)]
#[cfg_attr(feature = "bevy", derive(Component))]
#[cfg_attr(feature = "bevy", require(ObjectComponent))]
#[autotrait(extends=Object)]
pub struct TexComponent {
    pub width: u32,
    pub height: u32,
    pub bpp: u32,

    pub index_f: f32,
    pub index: i32,

    pub ext_path: String,
    pub use_ext_path: bool,

    pub bitmap: Option<Bitmap>
}

#[milo(class_name="Tex")]
#[derive(Default, Clone)]
#[cfg_attr(feature = "bevy", derive(Bundle))]
pub struct TexInstance {
    pub(crate) object: ObjectComponent,
    pub(crate) tex: TexComponent,
}