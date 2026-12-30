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
// package org.allbinary.logic.util.event
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPool;
use crate::org::allbinary::util::CircularIndexUtil::CircularIndexUtil;
use super::AllBinaryEventObjectFactoryInterface::AllBinaryEventObjectFactoryInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AllBinaryEventCircularPool {
    pub base: BaseCircularPool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AllBinaryEventCircularPool
impl crate::java::lang::JavaCycles::JavaTrace for AllBinaryEventCircularPool {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl AllBinaryEventCircularPool {
    

    pub fn new_struct(mut max: i32) -> Self {
        let mut this = Self {
            base: BaseCircularPool::new_struct(),
        };
        this.OBJECT_ARRAY = vec![None; (max) as usize];
        this.circularIndexUtil = { let java_value = (CircularIndexUtil::createInstance(max.clone())).clone(); java_value };
        this
    }

    pub fn new(mut max: i32) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(max)))))
    }
    

    pub fn initAllBinaryEventCircularPool(&mut self, mut allBinaryEventObjectFactoryInterface: Option<Rc<RefCell<dyn AllBinaryEventObjectFactoryInterface>>>) {
        jcall!(self.circularIndexUtil).setIndex(0);
        let mut size: i32 = jcall!(self.circularIndexUtil).getSize();
        for index in (0..size) {
            { let java_index = (index) as usize; self.OBJECT_ARRAY[java_index] = crate::java::lang::JavaSelf::java_box_reference(jcall!(allBinaryEventObjectFactoryInterface).getInstance()); };
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryEventCircularPool BaseCircularPool ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryEventCircularPool BaseCircularPool ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BaseCircularPool::default_struct(),
        }
    }
}
impl std::ops::Deref for AllBinaryEventCircularPool {
    type Target = BaseCircularPool;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AllBinaryEventCircularPool {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPoolDyn for AllBinaryEventCircularPool {
    fn as_BaseCircularPool(&self) -> &crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPool { &self.base }
    fn as_BaseCircularPool_mut(&mut self) -> &mut crate::org::allbinary::logic::util::cache::BaseCircularPool::BaseCircularPool { &mut self.base }
}


