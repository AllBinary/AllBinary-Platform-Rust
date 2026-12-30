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
// package org.allbinary.logic.math.vector
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::math::NoDecimalTrigTable::NoDecimalTrigTable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AxisMathVectorUtil {
    pub noDecimalTrigTable: Option<Rc<RefCell<NoDecimalTrigTable>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AxisMathVectorUtil
impl crate::java::lang::JavaCycles::JavaTrace for AxisMathVectorUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.noDecimalTrigTable, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.noDecimalTrigTable);
    }
}

pub static AxisMathVectorUtil_instance: crate::JavaStatic<Option<Rc<RefCell<AxisMathVectorUtil>>>> = crate::JavaStatic::new(|| AxisMathVectorUtil::new());

impl AxisMathVectorUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            noDecimalTrigTable: None,
        };
        this.noDecimalTrigTable = NoDecimalTrigTable::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<AxisMathVectorUtil>>> {
        return AxisMathVectorUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn calculateX(&mut self, mut magnitude: i64, mut angle: i32) -> i64 {
        return magnitude * jcall!(self.noDecimalTrigTable).cos(angle.clone()) / 10_i64;
    }
    

    pub fn calculateY(&mut self, mut magnitude: i64, mut angle: i32) -> i64 {
        return magnitude * jcall!(self.noDecimalTrigTable).sin(angle.clone()) / 10_i64;
    }
    

    pub fn calculateZ(&mut self, mut magnitude: i64, mut otherAngle: i32) -> i64 {
        return magnitude * jcall!(self.noDecimalTrigTable).sin(otherAngle.clone()) / 10_i64;
    }
}

