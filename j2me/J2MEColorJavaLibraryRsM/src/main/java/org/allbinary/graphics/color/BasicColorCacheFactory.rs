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
// package org.allbinary.graphics.color
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use super::BasicColor::BasicColor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct BasicColorCacheFactory {
    pub hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicColorCacheFactory
impl crate::java::lang::JavaCycles::JavaTrace for BasicColorCacheFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.hashtable, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.hashtable);
    }
}

pub static BasicColorCacheFactory_instance: crate::JavaStatic<Option<Rc<RefCell<BasicColorCacheFactory>>>> = crate::JavaStatic::new(|| BasicColorCacheFactory::new());

impl BasicColorCacheFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<BasicColorCacheFactory>>> {
        return BasicColorCacheFactory_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            hashtable: None,
        };
        this.hashtable = jcall!(StdUtil::getInstance()).createHashtable();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn add(&mut self, mut basicDefaultColor: Option<Rc<RefCell<BasicColor>>>) {
        { let java_receiver = self.hashtable.clone(); let java_arguments = (crate::java_into_object((Some((jcall!(basicDefaultColor).intValue()) as i32)).expect("NullPointerException")), crate::java_into_object(basicDefaultColor.clone()),); jcall!(java_receiver).put(java_arguments.0, java_arguments.1); };
    }
    

    // synchronized
    pub fn getAndOrCreate(&mut self, mut integer: Option<i32>) -> Option<Rc<RefCell<BasicColor>>> {
        let mut basicColor: Option<Rc<RefCell<BasicColor>>> = { let java_object = (jcall!(self.hashtable).get(crate::java_into_object((integer.clone()).expect("NullPointerException")))).clone(); java_object.as_ref().and_then(|object| object.borrow().downcast_ref::<Option<Rc<RefCell<BasicColor>>>>().expect("ClassCastException").clone()) };
        if basicColor.is_none() {
            basicColor = { let java_value = (jcall!(BasicColorFactory::BasicColorFactory::getInstance()).createInstance(((integer).unwrap() as i32))).clone(); java_value };
            jcall!(self.hashtable).put(crate::java_into_object((integer.clone()).expect("NullPointerException")), crate::java_into_object(basicColor.clone()));
        }
        return basicColor.clone();
    }
}

