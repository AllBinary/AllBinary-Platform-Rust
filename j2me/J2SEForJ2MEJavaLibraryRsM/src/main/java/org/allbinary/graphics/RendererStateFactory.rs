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
// package org.allbinary.graphics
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

pub struct RendererStateFactory {
    pub loaded: bool,
    pub surfaceChanged: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of RendererStateFactory
impl crate::java::lang::JavaCycles::JavaTrace for RendererStateFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static RendererStateFactory_instance: crate::JavaStatic<Option<Rc<RefCell<RendererStateFactory>>>> = crate::JavaStatic::new(|| RendererStateFactory::new());

impl RendererStateFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            loaded: false,
            surfaceChanged: false,
        };
        this.loaded = false;
        this.surfaceChanged = false;
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<RendererStateFactory>>> {
        return RendererStateFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn setLoaded(&mut self, mut loaded: bool) {
        self.loaded = loaded.clone();
    }
    

    pub fn isLoaded(&mut self) -> bool {
        return self.loaded.clone();
    }
    

    pub fn setSurfaceChanged(&mut self, mut initialized: bool) {
        self.surfaceChanged = initialized.clone();
    }
    

    pub fn isSurfaceChanged(&mut self) -> bool {
        return self.surfaceChanged.clone();
    }
}

