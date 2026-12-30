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
// package org.allbinary.logic.math
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use super::BasicDecimal::BasicDecimal;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct Orientation {
    pub yaw: Option<Rc<RefCell<BasicDecimal>>>,
    pub pitch: Option<Rc<RefCell<BasicDecimal>>>,
    pub roll: Option<Rc<RefCell<BasicDecimal>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of Orientation
impl crate::java::lang::JavaCycles::JavaTrace for Orientation {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.yaw, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.pitch, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.roll, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.yaw);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.pitch);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.roll);
    }
}

pub static mut Orientation_NONE: std::cell::LazyCell<Option<Rc<RefCell<Orientation>>>> = std::cell::LazyCell::new(|| Orientation::new(0, 0, 0));
pub static mut Orientation_SINGLETON: std::cell::LazyCell<Option<Rc<RefCell<Orientation>>>> = std::cell::LazyCell::new(|| Orientation::new(0, 0, 0));

impl Orientation {
    

    pub fn getInstance(mut yaw: i32, mut pitch: i32, mut roll: i32) -> Option<Rc<RefCell<Orientation>>> {
        jcall!(({ let java_field = jcall!(unsafe { Orientation_SINGLETON.clone() }).yaw.clone(); java_field })).setint(yaw.clone());
        jcall!(({ let java_field = jcall!(unsafe { Orientation_SINGLETON.clone() }).pitch.clone(); java_field })).setint(pitch.clone());
        jcall!(({ let java_field = jcall!(unsafe { Orientation_SINGLETON.clone() }).roll.clone(); java_field })).setint(roll.clone());
        return unsafe { Orientation_SINGLETON.clone() }.clone();
    }
    

    pub fn new_struct(mut yaw: i32, mut pitch: i32, mut roll: i32) -> Self {
        let mut this = Self {
            yaw: None,
            pitch: None,
            roll: None,
        };
        this.yaw = BasicDecimal::new(0_i64.clone());
        this.pitch = BasicDecimal::new(0_i64.clone());
        this.roll = BasicDecimal::new(0_i64.clone());
        jcall!(this.yaw).setint(yaw.clone());
        jcall!(this.pitch).setint(pitch.clone());
        jcall!(this.roll).setint(roll.clone());
        this
    }

    pub fn new(mut yaw: i32, mut pitch: i32, mut roll: i32) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(yaw, pitch, roll))))
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(String::from("Y: "));
        jcall!(stringBuffer).append(jcall!(self.yaw).toString());
        jcall!(stringBuffer).append(String::from(" P: "));
        jcall!(stringBuffer).append(jcall!(self.pitch).toString());
        jcall!(stringBuffer).append(String::from(" R: "));
        jcall!(stringBuffer).append(jcall!(self.roll).toString());
        return jcall!(stringBuffer).toString();
    }
}

