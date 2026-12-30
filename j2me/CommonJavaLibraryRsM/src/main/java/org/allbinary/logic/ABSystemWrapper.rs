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
use super::*;
use crate::jsinterop::annotations::JsType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ABSystemWrapper {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ABSystemWrapper
impl crate::java::lang::JavaCycles::JavaTrace for ABSystemWrapper {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static ABSystemWrapper_instance: crate::JavaStatic<Option<Rc<RefCell<ABSystemWrapper>>>> = crate::JavaStatic::new(|| ABSystemWrapper::new());

impl ABSystemWrapper {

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
    

    pub fn getInstance() -> Option<Rc<RefCell<ABSystemWrapper>>> {
        return ABSystemWrapper_instance.with(Clone::clone).clone();
    }
    

    pub fn arraycopy<T: Clone>(&mut self, src: &[T], srcPos: i32, dest: &mut [T], destPos: i32, length: i32) {
        
                { let java_copy_source = src[(srcPos) as usize..(srcPos + length) as usize].to_vec(); let java_copy_start = (destPos) as usize; let java_copy_end = java_copy_start + java_copy_source.len(); dest[java_copy_start..java_copy_end].clone_from_slice(&java_copy_source); };
    }
    

    pub fn currentTimeMillis(&mut self) -> i64 {
        return (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64);
    }
}

