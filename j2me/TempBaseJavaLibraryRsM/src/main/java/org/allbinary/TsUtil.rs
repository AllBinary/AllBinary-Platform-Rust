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
// package org.allbinary
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

fn java_string_hash(text: &str) -> i32 {
    text.chars().fold(0i32, |hash, character| hash.wrapping_mul(31).wrapping_add(character as i32))
}

//TempBase
pub struct TsUtil {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TsUtil
impl crate::java::lang::JavaCycles::JavaTrace for TsUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static TsUtil_instance: crate::JavaStatic<Option<Rc<RefCell<TsUtil>>>> = crate::JavaStatic::new(|| TsUtil::new());

impl TsUtil {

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
    

    pub fn getInstance() -> Option<Rc<RefCell<TsUtil>>> {
        return TsUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn longBitsToDouble(&mut self, mut bits: i64) -> f64 {
        return f64::from_bits((bits.clone()) as u64);
    }
    

    pub fn intBitsToFloat(&mut self, mut bits: i32) -> f32 {
        return f32::from_bits((bits.clone()) as u32);
    }
    

    pub fn hashCode(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> i32 {
        return (Rc::as_ptr(anyType.as_ref().expect("null reference")) as usize as i32);
    }
    

    // throws InterruptedException
    pub fn waitFor(&mut self, mut any: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut timeoutMillis: i64) {
        let mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = (any).clone();
        std::thread::sleep(std::time::Duration::from_millis((timeoutMillis.clone()) as u64));
    }
    

    pub fn compareTo(&mut self, mut a: String, mut b: String) -> i32 {
        return (a.cmp(&b.clone()) as i32);
    }
}

