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
// package org.allbinary.view
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::CenterStaticViewPositionFactory::CenterStaticViewPositionFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CenterViewPositionFactory {
    pub base: CenterStaticViewPositionFactory,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CenterViewPositionFactory
impl crate::java::lang::JavaCycles::JavaTrace for CenterViewPositionFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl CenterViewPositionFactory {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: CenterStaticViewPositionFactory::new_struct(),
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
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " CenterViewPositionFactory CenterStaticViewPositionFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::view::CenterStaticViewPositionFactory::CenterStaticViewPositionFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::view::CenterStaticViewPositionFactory::CenterStaticViewPositionFactoryDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " CenterViewPositionFactory CenterStaticViewPositionFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::view::CenterStaticViewPositionFactory::CenterStaticViewPositionFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::view::CenterStaticViewPositionFactory::CenterStaticViewPositionFactoryDyn>>));
        }
        this
    }
}
impl std::ops::Deref for CenterViewPositionFactory {
    type Target = CenterStaticViewPositionFactory;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for CenterViewPositionFactory {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::view::CenterStaticViewPositionFactory::CenterStaticViewPositionFactoryDyn for CenterViewPositionFactory {
    fn as_CenterStaticViewPositionFactory(&self) -> &crate::org::allbinary::view::CenterStaticViewPositionFactory::CenterStaticViewPositionFactory { &self.base }
    fn as_CenterStaticViewPositionFactory_mut(&mut self) -> &mut crate::org::allbinary::view::CenterStaticViewPositionFactory::CenterStaticViewPositionFactory { &mut self.base }
}


