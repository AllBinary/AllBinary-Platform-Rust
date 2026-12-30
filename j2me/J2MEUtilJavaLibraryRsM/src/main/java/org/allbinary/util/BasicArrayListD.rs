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
// package org.allbinary.util
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::jsinterop::annotations::JsType;
use crate::jsinterop::annotations::JsConstructor;
use super::BasicArrayListS::BasicArrayListS;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicArrayListD {
    pub base: BasicArrayListS,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicArrayListD
impl crate::java::lang::JavaCycles::JavaTrace for BasicArrayListD {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl BasicArrayListD {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: BasicArrayListS::new_struct(7),
        };
        // super(...) is in the struct literal above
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
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicArrayListD BasicArrayListS BasicArrayList ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::util::BasicArrayListD::BasicArrayListDDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayListD::BasicArrayListDDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::util::BasicArrayListS::BasicArrayListSDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayListS::BasicArrayListSDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " BasicArrayListD BasicArrayListS BasicArrayList ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::util::BasicArrayListS::BasicArrayListSDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayListS::BasicArrayListSDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " BasicArrayListD BasicArrayListS BasicArrayList ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>));
        }
        this
    }
}
impl std::ops::Deref for BasicArrayListD {
    type Target = BasicArrayListS;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BasicArrayListD {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait BasicArrayListDDyn: crate::org::allbinary::util::BasicArrayListS::BasicArrayListSDyn {
    fn as_BasicArrayListD(&self) -> &BasicArrayListD;
    fn as_BasicArrayListD_mut(&mut self) -> &mut BasicArrayListD;
}
impl BasicArrayListDDyn for BasicArrayListD {
    fn as_BasicArrayListD(&self) -> &BasicArrayListD { self }
    fn as_BasicArrayListD_mut(&mut self) -> &mut BasicArrayListD { self }
}

impl crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn for BasicArrayListD {
    fn as_BasicArrayList(&self) -> &crate::org::allbinary::util::BasicArrayList::BasicArrayList { &self.base.base }
    fn as_BasicArrayList_mut(&mut self) -> &mut crate::org::allbinary::util::BasicArrayList::BasicArrayList { &mut self.base.base }
}
impl crate::org::allbinary::util::BasicArrayListS::BasicArrayListSDyn for BasicArrayListD {
    fn as_BasicArrayListS(&self) -> &crate::org::allbinary::util::BasicArrayListS::BasicArrayListS { &self.base }
    fn as_BasicArrayListS_mut(&mut self) -> &mut crate::org::allbinary::util::BasicArrayListS::BasicArrayListS { &mut self.base }
}


