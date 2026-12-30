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

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ScaleFactorFactory {
    pub DEFAULT_SCALE_FACTOR: i32,
    pub DEFAULT_SCALE_VALUE: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ScaleFactorFactory
impl crate::java::lang::JavaCycles::JavaTrace for ScaleFactorFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static ScaleFactorFactory_instance: crate::JavaStatic<Option<Rc<RefCell<ScaleFactorFactory>>>> = crate::JavaStatic::new(|| ScaleFactorFactory::new());

impl ScaleFactorFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            DEFAULT_SCALE_FACTOR: 0,
            DEFAULT_SCALE_VALUE: 0,
        };
        this.DEFAULT_SCALE_FACTOR = 10;
        this.DEFAULT_SCALE_VALUE = 1024;
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ScaleFactorFactory>>> {
        return ScaleFactorFactory_instance.with(Clone::clone).clone();
    }
}

