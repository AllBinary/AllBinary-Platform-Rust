// 
// AllBinary Open License Version 1 
// Copyright (c) 2026 AllBinary 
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
use crate::Vector;
use super::*;
// use crate::java::util::Vector::Vector;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct VectorUtil {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of VectorUtil
impl crate::java::lang::JavaCycles::JavaTrace for VectorUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static VectorUtil_instance: crate::JavaStatic<Option<Rc<RefCell<VectorUtil>>>> = crate::JavaStatic::new(|| VectorUtil::new());

impl VectorUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<VectorUtil>>> {
        return VectorUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn getSize(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> i32 {
        if let Some(object) = &anyType {
            let stack = object.borrow().downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::util::ABStack::ABStack<crate::JavaObject>>>>>().cloned().flatten();
            if let Some(stack) = stack { return stack.borrow_mut().size(); }
        }

        let mut vector: Option<Rc<RefCell<Vector<crate::JavaObject>>>> = { let object = (anyType).clone(); object.as_ref().and_then(|o| o.borrow().downcast_ref::<Option<Rc<RefCell<crate::Vector<crate::JavaObject>>>>>().expect("ClassCastException: expected Vector").clone()) };
        return jcall!(vector).size();
    }
    

    pub fn elementAt(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut index: i32) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> {
        if let Some(object) = &anyType {
            let stack = object.borrow().downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::util::ABStack::ABStack<crate::JavaObject>>>>>().cloned().flatten();
            if let Some(stack) = stack { return stack.borrow_mut().elementAt(index); }
        }

        let mut vector: Option<Rc<RefCell<Vector<crate::JavaObject>>>> = { let object = (anyType).clone(); object.as_ref().and_then(|o| o.borrow().downcast_ref::<Option<Rc<RefCell<crate::Vector<crate::JavaObject>>>>>().expect("ClassCastException: expected Vector").clone()) };
        return jcall!(vector).elementAt(index.clone());
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}

