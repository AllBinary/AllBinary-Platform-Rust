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
// package org.allbinary.ai
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::lang::Exception::*;
use crate::java::lang::RuntimeException::*;
use super::ArtificialIntelligenceFactoryInterface::ArtificialIntelligenceFactoryInterface;
use super::ArtificialIntelligence::ArtificialIntelligence;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ArtificialIntelligenceFactory {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ArtificialIntelligenceFactory
impl crate::java::lang::JavaCycles::JavaTrace for ArtificialIntelligenceFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

impl ArtificialIntelligenceFactoryInterface for ArtificialIntelligenceFactory {
    fn getInstance(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>> { Self::getInstance(self, anyType) }
}

impl ArtificialIntelligenceFactory {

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
    pub fn getInstance(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>> {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}
pub trait ArtificialIntelligenceFactoryDyn: std::any::Any + crate::org::allbinary::ai::ArtificialIntelligenceFactoryInterface::ArtificialIntelligenceFactoryInterface {
    fn as_ArtificialIntelligenceFactory(&self) -> &ArtificialIntelligenceFactory;
    fn as_ArtificialIntelligenceFactory_mut(&mut self) -> &mut ArtificialIntelligenceFactory;
}
impl ArtificialIntelligenceFactoryDyn for ArtificialIntelligenceFactory {
    fn as_ArtificialIntelligenceFactory(&self) -> &ArtificialIntelligenceFactory { self }
    fn as_ArtificialIntelligenceFactory_mut(&mut self) -> &mut ArtificialIntelligenceFactory { self }
}


