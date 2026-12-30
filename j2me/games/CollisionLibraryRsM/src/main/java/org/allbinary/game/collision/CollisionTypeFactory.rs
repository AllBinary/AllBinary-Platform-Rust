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
// package org.allbinary.game.collision
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::CollisionType::CollisionType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CollisionTypeFactory {
    pub NONE: Option<Rc<RefCell<CollisionType>>>,
    pub DAMAGE: Option<Rc<RefCell<CollisionType>>>,
    pub PICKUP: Option<Rc<RefCell<CollisionType>>>,
    pub COLLISION: Option<Rc<RefCell<CollisionType>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CollisionTypeFactory
impl crate::java::lang::JavaCycles::JavaTrace for CollisionTypeFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NONE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DAMAGE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.PICKUP, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.COLLISION, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NONE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DAMAGE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.PICKUP);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.COLLISION);
    }
}

pub static mut CollisionTypeFactory_SINGLETON: std::cell::LazyCell<Option<Rc<RefCell<CollisionTypeFactory>>>> = std::cell::LazyCell::new(|| CollisionTypeFactory::new());

impl CollisionTypeFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            NONE: None,
            DAMAGE: None,
            PICKUP: None,
            COLLISION: None,
        };
        this.NONE = CollisionType::new(String::from("None"));
        this.DAMAGE = CollisionType::new(String::from("Damage"));
        this.PICKUP = CollisionType::new(String::from("Pickup"));
        this.COLLISION = CollisionType::new(String::from("Collision"));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<CollisionTypeFactory>>> {
        return unsafe { CollisionTypeFactory_SINGLETON.clone() }.clone();
    }
}

