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
// package org.allbinary.logic
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::util::ABHashMap::ABHashMap;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::org::allbinary::util::ABStack::ABStack;
use crate::org::allbinary::util::ABVector::ABVector;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

//ActualPlatform
pub struct StdUtil {
    pub EMPTY_VECTOR: Option<Rc<RefCell<ABVector<crate::JavaObject>>>>,
    pub NULL_TABLE: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>,
    pub NULL_MAP: Option<Rc<RefCell<ABHashMap<crate::JavaObject, crate::JavaObject>>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of StdUtil
impl crate::java::lang::JavaCycles::JavaTrace for StdUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.EMPTY_VECTOR, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NULL_TABLE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NULL_MAP, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.EMPTY_VECTOR);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NULL_TABLE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NULL_MAP);
    }
}

pub static StdUtil_instance: crate::JavaStatic<Option<Rc<RefCell<StdUtil>>>> = crate::JavaStatic::new(|| StdUtil::new());

impl StdUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            EMPTY_VECTOR: None,
            NULL_TABLE: None,
            NULL_MAP: None,
        };
        this.EMPTY_VECTOR = this.createVector();
        this.NULL_TABLE = this.createHashtable();
        this.NULL_MAP = this.createHashMap();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<StdUtil>>> {
        return StdUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn createStack(&mut self) -> Option<Rc<RefCell<ABStack<crate::JavaObject>>>> {
        return ABStack::new();
    }
    

    pub fn createVector(&mut self) -> Option<Rc<RefCell<ABVector<crate::JavaObject>>>> {
        return ABVector::new();
    }
    

    pub fn createHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        return ABHashtable::new();
    }
    

    pub fn createHashMap(&mut self) -> Option<Rc<RefCell<ABHashMap<crate::JavaObject, crate::JavaObject>>>> {
        return ABHashMap::new();
    }
}

