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
// package org.allbinary.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPool;
use crate::org::allbinary::util::CircularIndexUtil::CircularIndexUtil;
use crate::java::lang::Exception::*;
use super::AllBinaryLayerFactoryInterface::AllBinaryLayerFactoryInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AllBinaryLayerCircularPool {
    pub base: BaseCircularPool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AllBinaryLayerCircularPool
impl crate::java::lang::JavaCycles::JavaTrace for AllBinaryLayerCircularPool {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl AllBinaryLayerCircularPool {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: BaseCircularPool::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    // throws Exception
    pub fn initAllBinaryLayerCircularPool(&mut self, mut allbinaryLayerFactoryInterface: Option<Rc<RefCell<dyn AllBinaryLayerFactoryInterface>>>, mut total: i32) {
        self.circularIndexUtil = { let java_value = (CircularIndexUtil::createInstance(total.clone())).clone(); java_value };
        self.OBJECT_ARRAY = vec![None; (total) as usize];
        for localIndex in (0..total) {
            { let java_index = (localIndex) as usize; self.OBJECT_ARRAY[java_index] = crate::java::lang::JavaSelf::java_box_reference(jcall!(allbinaryLayerFactoryInterface).getInstance()); };
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryLayerCircularPool BaseCircularPool ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerCircularPool::AllBinaryLayerCircularPoolDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryLayerCircularPool BaseCircularPool ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>>));
        }
        this
    }
}
impl std::ops::Deref for AllBinaryLayerCircularPool {
    type Target = BaseCircularPool;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AllBinaryLayerCircularPool {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait AllBinaryLayerCircularPoolDyn: crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn {
    fn as_AllBinaryLayerCircularPool(&self) -> &AllBinaryLayerCircularPool;
    fn as_AllBinaryLayerCircularPool_mut(&mut self) -> &mut AllBinaryLayerCircularPool;
    fn initAllBinaryLayerCircularPool(&mut self, mut allbinaryLayerFactoryInterface: Option<Rc<RefCell<dyn AllBinaryLayerFactoryInterface>>>, mut total: i32) { AllBinaryLayerCircularPool::initAllBinaryLayerCircularPool(self.as_AllBinaryLayerCircularPool_mut(), allbinaryLayerFactoryInterface, total) }
}
impl AllBinaryLayerCircularPoolDyn for AllBinaryLayerCircularPool {
    fn as_AllBinaryLayerCircularPool(&self) -> &AllBinaryLayerCircularPool { self }
    fn as_AllBinaryLayerCircularPool_mut(&mut self) -> &mut AllBinaryLayerCircularPool { self }
}

impl crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn for AllBinaryLayerCircularPool {
    fn as_BaseCircularPool(&self) -> &crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPool { &self.base }
    fn as_BaseCircularPool_mut(&mut self) -> &mut crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPool { &mut self.base }
}


