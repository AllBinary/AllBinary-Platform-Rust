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
use super::J2MEGameInputMapping::J2MEGameInputMapping;
use super::NormalJ2MEDefaultGameInputMapping::NormalJ2MEDefaultGameInputMapping;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct NormalJ2MEGameInputMapping {
    pub base: J2MEGameInputMapping,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NormalJ2MEGameInputMapping
impl crate::java::lang::JavaCycles::JavaTrace for NormalJ2MEGameInputMapping {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl NormalJ2MEGameInputMapping {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: J2MEGameInputMapping::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getDefault(&mut self) -> Option<Rc<RefCell<InputToGameKeyMapping>>> {
        return jcall!(NormalJ2MEDefaultGameInputMapping::new()).getInputMapping();
    }
}
impl std::ops::Deref for NormalJ2MEGameInputMapping {
    type Target = J2MEGameInputMapping;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NormalJ2MEGameInputMapping {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::input::J2MEGameInputMapping::J2MEGameInputMappingDyn for NormalJ2MEGameInputMapping {
    fn as_J2MEGameInputMapping(&self) -> &crate::org::allbinary::game::input::J2MEGameInputMapping::J2MEGameInputMapping { &self.base }
    fn as_J2MEGameInputMapping_mut(&mut self) -> &mut crate::org::allbinary::game::input::J2MEGameInputMapping::J2MEGameInputMapping { &mut self.base }
}
impl crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn for NormalJ2MEGameInputMapping {
    fn as_PersistentInputMapping(&self) -> &crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMapping { &self.base.base }
    fn as_PersistentInputMapping_mut(&mut self) -> &mut crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMapping { &mut self.base.base }
    fn getDefault(&mut self) -> Option<Rc<RefCell<InputToGameKeyMapping>>> { Self::getDefault(self) }
    fn init(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface>>>) { crate::org::allbinary::game::input::J2MEGameInputMapping::J2MEGameInputMapping::init(crate::org::allbinary::game::input::J2MEGameInputMapping::J2MEGameInputMappingDyn::as_J2MEGameInputMapping_mut(self), p1) }
    fn isDelete(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool { crate::org::allbinary::game::input::J2MEGameInputMapping::J2MEGameInputMapping::isDelete(crate::org::allbinary::game::input::J2MEGameInputMapping::J2MEGameInputMappingDyn::as_J2MEGameInputMapping_mut(self), p1) }
    fn isSystemInput(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool { crate::org::allbinary::game::input::J2MEGameInputMapping::J2MEGameInputMapping::isSystemInput(crate::org::allbinary::game::input::J2MEGameInputMapping::J2MEGameInputMappingDyn::as_J2MEGameInputMapping_mut(self), p1) }
}


