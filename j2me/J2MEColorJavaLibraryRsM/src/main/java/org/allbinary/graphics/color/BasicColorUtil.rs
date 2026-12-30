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
// package org.allbinary.graphics.color
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::BasicColor::BasicColor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicColorUtil {
    pub ZERO_ARRAY: Vec<Option<Rc<RefCell<BasicColor>>>>,
    pub ALPHA: i32,
    pub isAlpha: bool,
    pub ffOpaque: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicColorUtil
impl crate::java::lang::JavaCycles::JavaTrace for BasicColorUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ZERO_ARRAY, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ZERO_ARRAY);
    }
}

pub static BasicColorUtil_instance: crate::JavaStatic<Option<Rc<RefCell<BasicColorUtil>>>> = crate::JavaStatic::new(|| BasicColorUtil::new());

impl BasicColorUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            ZERO_ARRAY: Vec::new(),
            ALPHA: 0,
            isAlpha: false,
            ffOpaque: false,
        };
        this.ZERO_ARRAY = vec![None; (0) as usize];
        this.ALPHA = 0xFF000000_u32 as i32;
        this.isAlpha = true;
        this.ffOpaque = true;
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<BasicColorUtil>>> {
        return BasicColorUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn getRGB(&mut self, mut red: i32, mut green: i32, mut blue: i32) -> i32 {
        let mut value: i32 = 0;
        if self.isAlpha {
            if self.ffOpaque {
                value = self.ALPHA.clone();
            }
        }
        value = (red << 16) | value;
        value = (green << 8) | value;
        value = blue | value;
        return value.clone();
    }
    

    pub fn getARGB(&mut self, mut alphaValue: i32, mut r: i32, mut g: i32, mut b: i32) -> i32 {
        return ((alphaValue << 24) & self.ALPHA) + ((r << 16) & 0x00FF0000) + ((g << 8) & 0x0000FF00) + (b & 0x000000FF);
    }
    

    pub fn get(&mut self, mut alphaValue: i32, mut color: i32) -> i32 {
        return ((alphaValue << 24) & self.ALPHA) + color;
    }
    

    pub fn invert(&mut self, mut color: i32) -> i32 {
        return (0xFFFFFF - color) | self.ALPHA;
    }
}

