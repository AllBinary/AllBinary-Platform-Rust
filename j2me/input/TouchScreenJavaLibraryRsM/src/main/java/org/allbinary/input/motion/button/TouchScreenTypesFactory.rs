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
// package org.allbinary.input.motion.button
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::TouchScreenType::TouchScreenType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TouchScreenTypesFactory {
    pub FINGER: Option<Rc<RefCell<TouchScreenType>>>,
    pub NOTOUCH: Option<Rc<RefCell<TouchScreenType>>>,
    pub STYLUS: Option<Rc<RefCell<TouchScreenType>>>,
    pub UNDEFINED: Option<Rc<RefCell<TouchScreenType>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TouchScreenTypesFactory
impl crate::java::lang::JavaCycles::JavaTrace for TouchScreenTypesFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.FINGER, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NOTOUCH, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.STYLUS, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.UNDEFINED, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.FINGER);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NOTOUCH);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.STYLUS);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.UNDEFINED);
    }
}

pub static TouchScreenTypesFactory_instance: crate::JavaStatic<Option<Rc<RefCell<TouchScreenTypesFactory>>>> = crate::JavaStatic::new(|| TouchScreenTypesFactory::new());

impl TouchScreenTypesFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            FINGER: None,
            NOTOUCH: None,
            STYLUS: None,
            UNDEFINED: None,
        };
        this.FINGER = TouchScreenType::new(String::from("Finger"));
        this.NOTOUCH = TouchScreenType::new(String::from("No Touch"));
        this.STYLUS = TouchScreenType::new(String::from("Stylus"));
        this.UNDEFINED = TouchScreenType::new(String::from("Undefined"));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<TouchScreenTypesFactory>>> {
        return TouchScreenTypesFactory_instance.with(Clone::clone).clone();
    }
}

