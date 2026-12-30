//
// AllBinary Open License Version 1
// Copyright (c) 2022 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
// 
// Generated Code Do Not Modify
// package org.allbinary.graphics.displayable.screen
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::paint::AboutPaintable::AboutPaintable;
use crate::org::allbinary::graphics::paint::NullPaintable::NullPaintable;
use crate::org::allbinary::graphics::paint::Paintable::Paintable;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AboutPaintableFactory {
    pub paintableArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>>>,
}

pub static AboutPaintableFactory_instance: crate::JavaStatic<Option<Rc<RefCell<AboutPaintableFactory>>>> = crate::JavaStatic::new(|| AboutPaintableFactory::new());

impl AboutPaintableFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<AboutPaintableFactory>>> {
        return AboutPaintableFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            paintableArray: Vec::new(),
        };
        this.paintableArray = vec![NullPaintable::getInstance()];
        let mut INFO: Vec<String> = vec![String::from("Built with the"), String::from("AllBinary Platform"), ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(), String::from("Comments or Questions:"), String::from("support@allbinary.com")];
        let mut DEVELOPERS: Vec<String> = vec![String::from("Developed By:"), String::from("Travis Berthelot")];
        this.paintableArray = { let java_value = (jcall!(AboutPaintable::getInstance(INFO.clone(), DEVELOPERS.clone())).getPaintableArrayInstance()).clone(); java_value };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
}

