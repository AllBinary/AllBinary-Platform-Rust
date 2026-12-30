//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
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
// package org.allbinary.game.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LayerPlacementType {
    pub r#type: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of LayerPlacementType
impl crate::java::lang::JavaCycles::JavaTrace for LayerPlacementType {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl LayerPlacementType {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut r#type: i32) -> Self {
        let mut this = Self {
            r#type: 0,
        };
        this.r#type = r#type.clone();
        this
    }

    pub fn new(mut r#type: i32) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(r#type))))
    }
    

    pub fn getType(&mut self) -> i32 {
        return self.r#type.clone();
    }
    

    pub fn setType(&mut self, mut r#type: i32) {
        self.r#type = r#type.clone();
    }
}

