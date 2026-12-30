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
// package org.allbinary.graphics.displayable
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::DisplayInfoSingleton::DisplayInfoSingleton;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct GameTickDisplayInfoSingleton {
    pub displayInfoSingleton: Option<Rc<RefCell<DisplayInfoSingleton>>>,
    pub lastWidth: i32,
    pub lastHeight: i32,
    pub lastHalfWidth: i32,
    pub lastHalfHeight: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GameTickDisplayInfoSingleton
impl crate::java::lang::JavaCycles::JavaTrace for GameTickDisplayInfoSingleton {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.displayInfoSingleton, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.displayInfoSingleton);
    }
}

pub static GameTickDisplayInfoSingleton_instance: crate::JavaStatic<Option<Rc<RefCell<GameTickDisplayInfoSingleton>>>> = crate::JavaStatic::new(|| GameTickDisplayInfoSingleton::new());

impl GameTickDisplayInfoSingleton {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            displayInfoSingleton: None,
            lastWidth: 0,
            lastHeight: 0,
            lastHalfWidth: 0,
            lastHalfHeight: 0,
        };
        this.displayInfoSingleton = DisplayInfoSingleton::getInstance();
        this.lastWidth = jcall!(this.displayInfoSingleton).getLastWidth();
        this.lastHeight = jcall!(this.displayInfoSingleton).getLastHeight();
        this.lastHalfWidth = jcall!(this.displayInfoSingleton).getLastHalfWidth();
        this.lastHalfHeight = jcall!(this.displayInfoSingleton).getLastHalfHeight();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<GameTickDisplayInfoSingleton>>> {
        return GameTickDisplayInfoSingleton_instance.with(Clone::clone).clone();
    }
    

    pub fn update(&mut self) {
        self.lastWidth = { let java_value = (jcall!(self.displayInfoSingleton).getLastWidth()).clone(); java_value };
        self.lastHeight = { let java_value = (jcall!(self.displayInfoSingleton).getLastHeight()).clone(); java_value };
        self.lastHalfWidth = { let java_value = (jcall!(self.displayInfoSingleton).getLastHalfWidth()).clone(); java_value };
        self.lastHalfHeight = { let java_value = (jcall!(self.displayInfoSingleton).getLastHalfHeight()).clone(); java_value };
    }
    

    pub fn getLastWidth(&mut self) -> i32 {
        return self.lastWidth.clone();
    }
    

    pub fn getLastHeight(&mut self) -> i32 {
        return self.lastHeight.clone();
    }
    

    pub fn getLastHalfWidth(&mut self) -> i32 {
        return self.lastHalfWidth.clone();
    }
    

    pub fn getLastHalfHeight(&mut self) -> i32 {
        return self.lastHalfHeight.clone();
    }
}

