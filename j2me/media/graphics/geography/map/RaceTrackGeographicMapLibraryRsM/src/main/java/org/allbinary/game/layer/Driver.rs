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
use super::Aggression::Aggression;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct Driver {
    pub turnSpeed: Option<i32>,
    pub trackPathSelectionSkill: Option<i32>,
    pub aggression: Option<Rc<RefCell<Aggression>>>,
}

pub static Driver_NULL_DRIVER: crate::JavaStatic<Option<Rc<RefCell<Driver>>>> = crate::JavaStatic::new(|| Driver::new({ let java_argument = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(0); java_argument }, { let java_argument = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(0); java_argument }, { let java_argument = Aggression::new({ let java_argument = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(0); java_argument }, { let java_argument = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(0); java_argument }, { let java_argument = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(0); java_argument }); java_argument }));

impl Driver {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut turnSpeed: Option<i32>, mut trackPathSelectionSkill: Option<i32>, mut aggression: Option<Rc<RefCell<Aggression>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(turnSpeed, trackPathSelectionSkill, aggression);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut turnSpeed: Option<i32>, mut trackPathSelectionSkill: Option<i32>, mut aggression: Option<Rc<RefCell<Aggression>>>) {
        let this: &mut Self = self;
        this.turnSpeed = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(0);
        this.trackPathSelectionSkill = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(0);
        { let java_arguments = (turnSpeed.clone(),); this.setTurnSpeed(java_arguments.0) };
        { let java_arguments = (trackPathSelectionSkill.clone(),); this.setTrackPathSelectionSkill(java_arguments.0) };
        this.aggression = aggression.clone();
    }

    pub fn new(mut turnSpeed: Option<i32>, mut trackPathSelectionSkill: Option<i32>, mut aggression: Option<Rc<RefCell<Aggression>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(turnSpeed, trackPathSelectionSkill, aggression);
        this
    }
    

    pub fn getTurnSpeed(&mut self) -> Option<i32> {
        return self.turnSpeed.clone();
    }
    

    pub fn setTurnSpeed(&mut self, mut turnSpeed: Option<i32>) {
        self.turnSpeed = turnSpeed.clone();
    }
    

    pub fn getTrackPathSelectionSkill(&mut self) -> Option<i32> {
        return self.trackPathSelectionSkill.clone();
    }
    

    pub fn setTrackPathSelectionSkill(&mut self, mut trackPathSelectionSkill: Option<i32>) {
        self.trackPathSelectionSkill = trackPathSelectionSkill.clone();
    }
    

    pub fn getAggression(&mut self) -> Option<Rc<RefCell<Aggression>>> {
        return self.aggression.clone();
    }
    

    pub fn setAggression(&mut self, mut aggression: Option<Rc<RefCell<Aggression>>>) {
        self.aggression = aggression.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " Driver ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            turnSpeed: None,
            trackPathSelectionSkill: None,
            aggression: None,
        }
    }
}

