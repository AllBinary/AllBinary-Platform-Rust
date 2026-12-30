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
// package org.allbinary.device
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::khronos::opengles::GL10::GL10;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct LoadTextures {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of LoadTextures
impl crate::java::lang::JavaCycles::JavaTrace for LoadTextures {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl LoadTextures {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    // throws Exception
    pub fn load(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>) {
    }
}
pub trait LoadTexturesDyn: std::any::Any {
    fn as_LoadTextures(&self) -> &LoadTextures;
    fn as_LoadTextures_mut(&mut self) -> &mut LoadTextures;
    fn load(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>) { LoadTextures::load(self.as_LoadTextures_mut(), gl) }
}
impl LoadTexturesDyn for LoadTextures {
    fn as_LoadTextures(&self) -> &LoadTextures { self }
    fn as_LoadTextures_mut(&mut self) -> &mut LoadTextures { self }
}


