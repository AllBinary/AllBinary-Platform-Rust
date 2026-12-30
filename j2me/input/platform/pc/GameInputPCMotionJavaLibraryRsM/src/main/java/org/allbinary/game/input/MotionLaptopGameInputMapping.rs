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
// package org.allbinary.game.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::input::mapping::InputToGameKeyMapping::InputToGameKeyMapping;
use super::PCGameInputMapping::PCGameInputMapping;
use super::MotionLaptopDefaultGameInputMapping::MotionLaptopDefaultGameInputMapping;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct MotionLaptopGameInputMapping {
    pub base: PCGameInputMapping,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of MotionLaptopGameInputMapping
impl crate::java::lang::JavaCycles::JavaTrace for MotionLaptopGameInputMapping {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl MotionLaptopGameInputMapping {

    pub fn new_struct() -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct();
        java_value
    }

    // The Java default constructor on the object (base default constructor and field initializers)
    pub fn init_struct(&mut self) {
        let this: &mut Self = self;
        this.base.init_struct();
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct();
        this
    }
    

    pub fn getDefault(&mut self) -> Option<Rc<RefCell<InputToGameKeyMapping>>> {
        return jcall!(MotionLaptopDefaultGameInputMapping::new()).getInputMapping();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " MotionLaptopGameInputMapping PCGameInputMapping PersistentInputMapping ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMappingDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " MotionLaptopGameInputMapping PCGameInputMapping PersistentInputMapping ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMappingDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " MotionLaptopGameInputMapping PCGameInputMapping PersistentInputMapping ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: PCGameInputMapping::default_struct(),
        }
    }
}
impl std::ops::Deref for MotionLaptopGameInputMapping {
    type Target = PCGameInputMapping;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for MotionLaptopGameInputMapping {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMappingDyn for MotionLaptopGameInputMapping {
    fn as_PCGameInputMapping(&self) -> &crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMapping { &self.base }
    fn as_PCGameInputMapping_mut(&mut self) -> &mut crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMapping { &mut self.base }
}
impl crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn for MotionLaptopGameInputMapping {
    fn as_PersistentInputMapping(&self) -> &crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMapping { &self.base.base }
    fn as_PersistentInputMapping_mut(&mut self) -> &mut crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMapping { &mut self.base.base }
    fn getDefault(&mut self) -> Option<Rc<RefCell<InputToGameKeyMapping>>> { Self::getDefault(self) }
    fn init(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface>>>) { crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMapping::init(crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMappingDyn::as_PCGameInputMapping_mut(self), p1) }
    fn isDelete(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool { crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMapping::isDelete(crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMappingDyn::as_PCGameInputMapping_mut(self), p1) }
    fn isSystemInput(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool { crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMapping::isSystemInput(crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMappingDyn::as_PCGameInputMapping_mut(self), p1) }
}


