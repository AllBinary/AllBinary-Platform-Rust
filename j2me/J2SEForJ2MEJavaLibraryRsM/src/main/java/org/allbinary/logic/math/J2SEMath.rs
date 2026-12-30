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
// package org.allbinary.logic.math
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct J2SEMath {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of J2SEMath
impl crate::java::lang::JavaCycles::JavaTrace for J2SEMath {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static J2SEMath_instance: crate::JavaStatic<Option<Rc<RefCell<J2SEMath>>>> = crate::JavaStatic::new(|| J2SEMath::new());

impl J2SEMath {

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
    

    pub fn getInstance() -> Option<Rc<RefCell<J2SEMath>>> {
        return J2SEMath_instance.with(Clone::clone).clone();
    }
    

    pub fn round(&mut self, mut value: f32) -> i32 {
        return ((value.clone()) as f32).round() as i32;
    }
    

    pub fn abs(&mut self, mut value: f32) -> f32 {
        return (if (value < 0.0_f32) { -value } else { value.clone() });
    }
    

    pub fn absdouble(&mut self, mut value: f64) -> f64 {
        return (if (value < 0.0) { -value } else { value.clone() });
    }
}

