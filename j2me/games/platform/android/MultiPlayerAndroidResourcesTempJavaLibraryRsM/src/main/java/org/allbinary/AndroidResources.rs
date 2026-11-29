// Generated Code Do Not Modify
// package org.allbinary
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::testgamedemo::R::R;
use crate::org::allbinary::game::testgamedemo::R::drawable;
use crate::org::allbinary::game::testgamedemo::R::id;
use crate::org::allbinary::game::testgamedemo::R::layout;
use crate::org::allbinary::game::testgamedemo::R::raw;
use crate::org::allbinary::game::testgamedemo::R::string;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct AndroidResources {
    pub drawable: Option<Rc<RefCell<drawable>>>,
    pub id: Option<Rc<RefCell<id>>>,
    pub layout: Option<Rc<RefCell<layout>>>,
    pub raw: Option<Rc<RefCell<raw>>>,
    pub string: Option<Rc<RefCell<string>>>,
}

pub static AndroidResources_instance: crate::JavaStatic<Option<Rc<RefCell<AndroidResources>>>> = crate::JavaStatic::new(|| AndroidResources::new());

impl AndroidResources {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            drawable: None,
            id: None,
            layout: None,
            raw: None,
            string: None,
        };
        this.drawable = drawable::new();
        this.id = id::new();
        this.layout = layout::new();
        this.raw = raw::new();
        this.string = string::new();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<AndroidResources>>> {
        return AndroidResources_instance.with(Clone::clone).clone();
    }
}

