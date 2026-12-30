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
// package org.allbinary.game.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct Aggression {
    pub ram: Option<i32>,
    pub projectile: Option<i32>,
    pub drops: Option<i32>,
}


impl Aggression {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut ram: Option<i32>, mut projectile: Option<i32>, mut drops: Option<i32>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(ram, projectile, drops);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut ram: Option<i32>, mut projectile: Option<i32>, mut drops: Option<i32>) {
        let this: &mut Self = self;
        this.ram = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(0);
        this.projectile = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(0);
        this.drops = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(0);
        { let java_arguments = (ram.clone(),); this.setRam(java_arguments.0) };
        { let java_arguments = (projectile.clone(),); this.setProjectile(java_arguments.0) };
        { let java_arguments = (drops.clone(),); this.setDrops(java_arguments.0) };
    }

    pub fn new(mut ram: Option<i32>, mut projectile: Option<i32>, mut drops: Option<i32>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(ram, projectile, drops);
        this
    }
    

    pub fn getRam(&mut self) -> Option<i32> {
        return self.ram.clone();
    }
    

    pub fn setRam(&mut self, mut ram: Option<i32>) {
        self.ram = ram.clone();
    }
    

    pub fn getProjectile(&mut self) -> Option<i32> {
        return self.projectile.clone();
    }
    

    pub fn setProjectile(&mut self, mut projectile: Option<i32>) {
        self.projectile = projectile.clone();
    }
    

    pub fn getDrops(&mut self) -> Option<i32> {
        return self.drops.clone();
    }
    

    pub fn setDrops(&mut self, mut drops: Option<i32>) {
        self.drops = drops.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " Aggression ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            ram: None,
            projectile: None,
            drops: None,
        }
    }
}

