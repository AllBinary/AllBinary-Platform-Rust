// Generated Code Do Not Modify
// package org.allbinary.graphics
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::platform::graphics::PlatformBitmapBase::PlatformBitmapBase;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct OpenGLBitmap {
    pub base: PlatformBitmapBase,
    pub bitmap: Option<Rc<RefCell<Box<dyn std::any::Any>>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLBitmap
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLBitmap {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.bitmap, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.bitmap);
    }
}


impl OpenGLBitmap {
    

    pub fn new_struct(mut bitmap: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Self {
        let mut this = Self {
            base: PlatformBitmapBase::new_struct(),
            bitmap: None,
        };
        this.bitmap = bitmap.clone();
        this
    }

    pub fn new(mut bitmap: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(bitmap))))
    }
    

    pub fn getPixels(&mut self, mut pixels: Vec<i32>, mut offset: i32, mut stride: i32, mut x: i32, mut y: i32, mut width: i32, mut height: i32) {
    }
    

    pub fn setPixels(&mut self, mut pixels: Vec<i32>, mut offset: i32, mut stride: i32, mut x: i32, mut y: i32, mut width: i32, mut height: i32) {
    }
    

    pub fn recycle(&mut self) {
    }
}
impl std::ops::Deref for OpenGLBitmap {
    type Target = PlatformBitmapBase;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for OpenGLBitmap {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::platform::graphics::PlatformBitmapBase::PlatformBitmapBaseDyn for OpenGLBitmap {
    fn as_PlatformBitmapBase(&self) -> &crate::org::allbinary::platform::graphics::PlatformBitmapBase::PlatformBitmapBase { &self.base }
    fn as_PlatformBitmapBase_mut(&mut self) -> &mut crate::org::allbinary::platform::graphics::PlatformBitmapBase::PlatformBitmapBase { &mut self.base }
}


