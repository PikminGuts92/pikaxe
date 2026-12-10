use bevy_ecs::prelude::*;
use pikaxe_derive::{autotrait, milo};
use pyo3::{prelude::*, types::PyType};
use super::{Object, ObjectComponent, Objects};

#[derive(Default, Clone)]
#[cfg_attr(feature = "bevy", derive(Component))]
#[cfg_attr(feature = "bevy", require(ObjectComponent))]
#[autotrait(extends=Object)]
pub struct ObjectDirComponent {
    //pub entries: Vec<ObjectNamedPointer>,
    pub entries: Vec<Objects>,
}

#[milo(class_name="ObjectDir")]
#[derive(Default, Clone)]
#[cfg_attr(feature = "bevy", derive(Bundle))]
pub struct ObjectDirInstance {
    pub(crate) object: ObjectComponent,
    pub(crate) object_dir: ObjectDirComponent,
}
