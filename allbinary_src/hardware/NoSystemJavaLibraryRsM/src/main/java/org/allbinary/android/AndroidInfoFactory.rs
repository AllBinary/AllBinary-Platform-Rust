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
// package org.allbinary.android
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct AndroidInfoFactory {
    pub version: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AndroidInfoFactory
impl crate::java::lang::JavaCycles::JavaTrace for AndroidInfoFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static AndroidInfoFactory_instance: crate::JavaStatic<Option<Rc<RefCell<AndroidInfoFactory>>>> = crate::JavaStatic::new(|| AndroidInfoFactory::new());

impl AndroidInfoFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            version: 0,
        };
        this.version = 8;
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<AndroidInfoFactory>>> {
        return AndroidInfoFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn getVersion(&mut self) -> i32 {
        return self.version.clone();
    }
}

