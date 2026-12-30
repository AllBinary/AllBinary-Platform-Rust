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
// package org.allbinary.animation.transition.shake
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::ShakeEvent::ShakeEvent;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ShakeEventFactory {
    pub MICRO: Option<Rc<RefCell<ShakeEvent>>>,
    pub SMALL: Option<Rc<RefCell<ShakeEvent>>>,
    pub MEDIUM: Option<Rc<RefCell<ShakeEvent>>>,
    pub LARGE: Option<Rc<RefCell<ShakeEvent>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ShakeEventFactory
impl crate::java::lang::JavaCycles::JavaTrace for ShakeEventFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MICRO, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.SMALL, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MEDIUM, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LARGE, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MICRO);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.SMALL);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MEDIUM);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LARGE);
    }
}

pub static ShakeEventFactory_instance: crate::JavaStatic<Option<Rc<RefCell<ShakeEventFactory>>>> = crate::JavaStatic::new(|| ShakeEventFactory::new());

impl ShakeEventFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            MICRO: None,
            SMALL: None,
            MEDIUM: None,
            LARGE: None,
        };
        this.MICRO = ShakeEvent::new();
        this.SMALL = ShakeEvent::new();
        this.MEDIUM = ShakeEvent::new();
        this.LARGE = ShakeEvent::new();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<ShakeEventFactory>>> {
        return ShakeEventFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn init(&mut self) {
    }
}

