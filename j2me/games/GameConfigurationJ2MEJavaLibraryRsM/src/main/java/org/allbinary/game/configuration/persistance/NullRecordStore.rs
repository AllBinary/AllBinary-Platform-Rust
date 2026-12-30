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
// package org.allbinary.game.configuration.persistance
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::rms::RecordStore::RecordStore;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct NullRecordStore {
    pub base: RecordStore,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NullRecordStore
impl crate::java::lang::JavaCycles::JavaTrace for NullRecordStore {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static mut NullRecordStore_NULL_RECORD_STORE: std::cell::LazyCell<Option<Rc<RefCell<NullRecordStore>>>> = std::cell::LazyCell::new(|| NullRecordStore::new());

impl NullRecordStore {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: RecordStore::new_struct(),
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
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " NullRecordStore RecordStore ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::rms::RecordStore::RecordStoreDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::rms::RecordStore::RecordStoreDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " NullRecordStore RecordStore ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::javax::microedition::rms::RecordStore::RecordStoreDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::javax::microedition::rms::RecordStore::RecordStoreDyn>>));
        }
        this
    }
}
impl std::ops::Deref for NullRecordStore {
    type Target = RecordStore;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NullRecordStore {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::javax::microedition::rms::RecordStore::RecordStoreDyn for NullRecordStore {
    fn as_RecordStore(&self) -> &crate::javax::microedition::rms::RecordStore::RecordStore { &self.base }
    fn as_RecordStore_mut(&mut self) -> &mut crate::javax::microedition::rms::RecordStore::RecordStore { &mut self.base }
}


