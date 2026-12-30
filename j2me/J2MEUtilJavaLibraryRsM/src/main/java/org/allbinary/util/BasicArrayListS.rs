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
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::jsinterop::annotations::JsConstructor;
use super::BasicArrayList::BasicArrayList;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicArrayListS {
    pub base: BasicArrayList,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicArrayListS
impl crate::java::lang::JavaCycles::JavaTrace for BasicArrayListS {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl BasicArrayListS {
    

    pub fn new_struct(mut size: i32) -> Self {
        let mut this = Self {
            base: BasicArrayList::new_struct({ let java_argument = ({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT_ARRAY.clone(); java_field }).clone(); java_argument }),
        };
        // super(...) is in the struct literal above
        if size < 0 {
            panic!("{:?}", format!("{}: {:?}", "IllegalArgumentException", ({ let java_argument = jcall!(StringMaker::new()).append(String::from("Init Size Exception: ")).appendint(size.clone()).toString(); java_argument })));
        }
        this.objectArray = vec![None; (size) as usize];
        this
    }

    pub fn new(mut size: i32) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(size)))))
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicArrayListS BasicArrayList ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::util::BasicArrayListS::BasicArrayListSDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayListS::BasicArrayListSDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " BasicArrayListS BasicArrayList ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BasicArrayList::default_struct(),
        }
    }
}
impl std::ops::Deref for BasicArrayListS {
    type Target = BasicArrayList;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BasicArrayListS {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait BasicArrayListSDyn: crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn {
    fn as_BasicArrayListS(&self) -> &BasicArrayListS;
    fn as_BasicArrayListS_mut(&mut self) -> &mut BasicArrayListS;
}
impl BasicArrayListSDyn for BasicArrayListS {
    fn as_BasicArrayListS(&self) -> &BasicArrayListS { self }
    fn as_BasicArrayListS_mut(&mut self) -> &mut BasicArrayListS { self }
}

impl crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn for BasicArrayListS {
    fn as_BasicArrayList(&self) -> &crate::org::allbinary::util::BasicArrayList::BasicArrayList { &self.base }
    fn as_BasicArrayList_mut(&mut self) -> &mut crate::org::allbinary::util::BasicArrayList::BasicArrayList { &mut self.base }
}


