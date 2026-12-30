// 
// AllBinary Open License Version 1 
// Copyright (c) 2025 AllBinary 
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
// package org.allbinary.media.audio
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::sound::sampled::Control::Control;
use crate::javax::sound::sampled::Control::Type;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct NullJ2SEControl {
    pub base: Control,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NullJ2SEControl
impl crate::java::lang::JavaCycles::JavaTrace for NullJ2SEControl {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl NullJ2SEControl {
    

    pub fn new_struct(mut r#type: Option<Rc<RefCell<Type>>>) -> Self {
        let mut this = Self {
            base: Control::new_struct(r#type.clone()),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut r#type: Option<Rc<RefCell<Type>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(r#type))))
    }
}
impl std::ops::Deref for NullJ2SEControl {
    type Target = Control;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NullJ2SEControl {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::javax::sound::sampled::Control::ControlDyn for NullJ2SEControl {
    fn as_Control(&self) -> &crate::javax::sound::sampled::Control::Control { &self.base }
    fn as_Control_mut(&mut self) -> &mut crate::javax::sound::sampled::Control::Control { &mut self.base }
}


