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
// package org.allbinary.logic.system.os
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::GenericOperatingSystem::GenericOperatingSystem;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct NoOperatingSystem {
    pub base: GenericOperatingSystem,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NoOperatingSystem
impl crate::java::lang::JavaCycles::JavaTrace for NoOperatingSystem {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static NoOperatingSystem_NO_OPERATING_SYSTEM: crate::JavaStatic<Option<Rc<RefCell<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>>>> = crate::JavaStatic::new(|| GenericOperatingSystem::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>>));

impl NoOperatingSystem {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: GenericOperatingSystem::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::os::OperatingSystemInterface::OperatingSystemInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::os::OperatingSystemInterface::OperatingSystemInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " NoOperatingSystem GenericOperatingSystem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " NoOperatingSystem GenericOperatingSystem ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn>>));
        }
        this
    }
}
impl std::ops::Deref for NoOperatingSystem {
    type Target = GenericOperatingSystem;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NoOperatingSystem {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn for NoOperatingSystem {
    fn as_GenericOperatingSystem(&self) -> &crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystem { &self.base }
    fn as_GenericOperatingSystem_mut(&mut self) -> &mut crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystem { &mut self.base }
}
impl crate::org::allbinary::logic::system::os::OperatingSystemInterface::OperatingSystemInterface for NoOperatingSystem {
    fn getName(&mut self) -> String { crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystem::getName(crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn::as_GenericOperatingSystem_mut(self)) }
    fn getVersion(&mut self) -> String { crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystem::getVersion(crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn::as_GenericOperatingSystem_mut(self)) }
    fn getArch(&mut self) -> String { crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystem::getArch(crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn::as_GenericOperatingSystem_mut(self)) }
    fn getCharacterSet(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::logic::java::character::CharacterSet::CharacterSet>>> { crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystem::getCharacterSet(crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn::as_GenericOperatingSystem_mut(self)) }
    fn isOverScan(&mut self) -> bool { crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystem::isOverScan(crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn::as_GenericOperatingSystem_mut(self)) }
    fn getOverScanXPercent(&mut self) -> i32 { crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystem::getOverScanXPercent(crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn::as_GenericOperatingSystem_mut(self)) }
    fn getOverScanYPercent(&mut self) -> i32 { crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystem::getOverScanYPercent(crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn::as_GenericOperatingSystem_mut(self)) }
    fn isScalable(&mut self) -> bool { crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystem::isScalable(crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn::as_GenericOperatingSystem_mut(self)) }
    fn isAutoHide(&mut self) -> bool { crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystem::isAutoHide(crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn::as_GenericOperatingSystem_mut(self)) }
    fn toString(&mut self) -> String { crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystem::toString(crate::org::allbinary::logic::system::os::GenericOperatingSystem::GenericOperatingSystemDyn::as_GenericOperatingSystem_mut(self)) }
}


