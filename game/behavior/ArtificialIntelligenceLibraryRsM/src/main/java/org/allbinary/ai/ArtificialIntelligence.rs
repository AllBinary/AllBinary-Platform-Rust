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
// package org.allbinary.ai
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::java::lang::Exception::*;
use super::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ArtificialIntelligence {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ArtificialIntelligence
impl crate::java::lang::JavaCycles::JavaTrace for ArtificialIntelligence {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static ArtificialIntelligence_AI_ID: crate::JavaStatic<i32> = crate::JavaStatic::new(|| 2);
pub static ArtificialIntelligence_instance: crate::JavaStatic<Option<Rc<RefCell<dyn ArtificialIntelligenceDyn>>>> = crate::JavaStatic::new(|| ArtificialIntelligence::new().map(|reference| reference as Rc<RefCell<dyn ArtificialIntelligenceDyn>>));
impl ArtificialIntelligenceInterface for ArtificialIntelligence {
    fn processAI(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processAI(self, layerManager) }
}
impl crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface for ArtificialIntelligence {
    fn getId(&mut self) -> i32 { Self::getId(self) }
}

impl ArtificialIntelligence {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn ArtificialIntelligenceDyn>>> {
        return ArtificialIntelligence_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct()))))
    }
    

    // throws Exception
    pub fn processAI(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
    }
    

    pub fn getId(&mut self) -> i32 {
        return 1;
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn ArtificialIntelligenceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn ArtificialIntelligenceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}
pub trait ArtificialIntelligenceDyn: std::any::Any {
    fn as_ArtificialIntelligence(&self) -> &ArtificialIntelligence;
    fn as_ArtificialIntelligence_mut(&mut self) -> &mut ArtificialIntelligence;
    fn processAI(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { ArtificialIntelligence::processAI(self.as_ArtificialIntelligence_mut(), layerManager) }
    fn getId(&mut self) -> i32 { ArtificialIntelligence::getId(self.as_ArtificialIntelligence_mut()) }
}
impl ArtificialIntelligenceDyn for ArtificialIntelligence {
    fn as_ArtificialIntelligence(&self) -> &ArtificialIntelligence { self }
    fn as_ArtificialIntelligence_mut(&mut self) -> &mut ArtificialIntelligence { self }
}


