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
use crate::javax::microedition::rms::RecordFilter::RecordFilter;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct NullRecordFilter {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NullRecordFilter
impl crate::java::lang::JavaCycles::JavaTrace for NullRecordFilter {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static mut NullRecordFilter_NULL_RECORD_FILTER: std::cell::LazyCell<Option<Rc<RefCell<NullRecordFilter>>>> = std::cell::LazyCell::new(|| NullRecordFilter::new());
impl RecordFilter for NullRecordFilter {
    fn matches(&mut self, mut candidate: Vec<i8>) -> bool { Self::matches(self, candidate) }
}

impl NullRecordFilter {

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
    

    pub fn matches(&mut self, mut candidate: Vec<i8>) -> bool {
        return true;
    }
}

