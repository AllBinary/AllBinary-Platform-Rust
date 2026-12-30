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
// package org.allbinary.game.physics.acceleration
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

pub struct BasicAccelerationProperties {
    pub forward: i32,
    pub reverse: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicAccelerationProperties
impl crate::java::lang::JavaCycles::JavaTrace for BasicAccelerationProperties {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl BasicAccelerationProperties {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut forward: i32, mut reverse: i32) -> Self {
        let mut this = Self {
            forward: 0,
            reverse: 0,
        };
        this.setForward(forward.clone());
        this.setReverse(reverse.clone());
        this
    }

    pub fn new(mut forward: i32, mut reverse: i32) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(forward, reverse))))
    }
    

    pub fn setReverse(&mut self, mut reverse: i32) {
        self.reverse = reverse.clone();
    }
    

    pub fn getReverse(&mut self) -> i32 {
        return self.reverse.clone();
    }
    

    pub fn setForward(&mut self, mut forward: i32) {
        self.forward = forward.clone();
    }
    

    pub fn getForward(&mut self) -> i32 {
        return self.forward.clone();
    }
}

