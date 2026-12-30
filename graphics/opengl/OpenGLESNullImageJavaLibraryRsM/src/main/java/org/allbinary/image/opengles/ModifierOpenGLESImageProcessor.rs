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
// package org.allbinary.image.opengles
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::OpenGLESImageProcessor::OpenGLESImageProcessor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ModifierOpenGLESImageProcessor {
    pub base: OpenGLESImageProcessor,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ModifierOpenGLESImageProcessor
impl crate::java::lang::JavaCycles::JavaTrace for ModifierOpenGLESImageProcessor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static ModifierOpenGLESImageProcessor_instanceC: crate::JavaStatic<Option<Rc<RefCell<ModifierOpenGLESImageProcessor>>>> = crate::JavaStatic::new(|| ModifierOpenGLESImageProcessor::new());

impl ModifierOpenGLESImageProcessor {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: OpenGLESImageProcessor::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ModifierOpenGLESImageProcessor>>> {
        return ModifierOpenGLESImageProcessor_instanceC.with(Clone::clone).clone();
    }
}
impl std::ops::Deref for ModifierOpenGLESImageProcessor {
    type Target = OpenGLESImageProcessor;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ModifierOpenGLESImageProcessor {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::image::opengles::OpenGLESImageProcessor::OpenGLESImageProcessorDyn for ModifierOpenGLESImageProcessor {
    fn as_OpenGLESImageProcessor(&self) -> &crate::org::allbinary::image::opengles::OpenGLESImageProcessor::OpenGLESImageProcessor { &self.base }
    fn as_OpenGLESImageProcessor_mut(&mut self) -> &mut crate::org::allbinary::image::opengles::OpenGLESImageProcessor::OpenGLESImageProcessor { &mut self.base }
}


