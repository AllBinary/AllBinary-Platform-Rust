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
use crate::org::allbinary::game::physics::FrictionProperties::FrictionProperties;
use crate::org::allbinary::game::physics::friction::FrictionData::FrictionData;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct VehicleFrictionProperties {
    pub base: FrictionProperties,
    pub TIRE_FRICTION_NOMINATOR: i32,
    pub BRAKE_FRICTION_NOMINATOR: i32,
    pub AIR_FRICTION_NOMINATOR: i32,
    pub CRASH_FRICTION_NOMINATOR: i32,
}


impl VehicleFrictionProperties {
    

    pub fn new_struct(mut tireFriction: i32, mut brakeFriction: i32, mut airFriction: i32, mut crashFriction: i32) -> Self {
        let mut this = Self {
            base: FrictionProperties::new_struct(),
            TIRE_FRICTION_NOMINATOR: 0,
            BRAKE_FRICTION_NOMINATOR: 0,
            AIR_FRICTION_NOMINATOR: 0,
            CRASH_FRICTION_NOMINATOR: 0,
        };
        this.TIRE_FRICTION_NOMINATOR = { let java_value = (FrictionData::getFrictionDenominator() - tireFriction).clone(); java_value };
        this.BRAKE_FRICTION_NOMINATOR = { let java_value = (FrictionData::getFrictionDenominator() - brakeFriction).clone(); java_value };
        this.AIR_FRICTION_NOMINATOR = { let java_value = (FrictionData::getFrictionDenominator() - airFriction).clone(); java_value };
        this.CRASH_FRICTION_NOMINATOR = { let java_value = (FrictionData::getFrictionDenominator() - crashFriction).clone(); java_value };
        this
    }

    pub fn new(mut tireFriction: i32, mut brakeFriction: i32, mut airFriction: i32, mut crashFriction: i32) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct(tireFriction, brakeFriction, airFriction, crashFriction)))))
    }
    

    pub fn getTireFrictionNominator(&mut self) -> i32 {
        return self.TIRE_FRICTION_NOMINATOR.clone();
    }
    

    pub fn getBrakeFrictionNominator(&mut self) -> i32 {
        return self.BRAKE_FRICTION_NOMINATOR.clone();
    }
    

    pub fn getAirFrictionNominator(&mut self) -> i32 {
        return self.AIR_FRICTION_NOMINATOR.clone();
    }
    

    pub fn getCrashFrictionNominator(&mut self) -> i32 {
        return self.CRASH_FRICTION_NOMINATOR.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " VehicleFrictionProperties FrictionProperties ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::physics::FrictionProperties::FrictionPropertiesDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::physics::FrictionProperties::FrictionPropertiesDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " VehicleFrictionProperties FrictionProperties ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::physics::FrictionProperties::FrictionPropertiesDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::physics::FrictionProperties::FrictionPropertiesDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: FrictionProperties::default_struct(),
            TIRE_FRICTION_NOMINATOR: 0,
            BRAKE_FRICTION_NOMINATOR: 0,
            AIR_FRICTION_NOMINATOR: 0,
            CRASH_FRICTION_NOMINATOR: 0,
        }
    }
}
impl std::ops::Deref for VehicleFrictionProperties {
    type Target = FrictionProperties;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for VehicleFrictionProperties {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::physics::FrictionProperties::FrictionPropertiesDyn for VehicleFrictionProperties {
    fn as_FrictionProperties(&self) -> &crate::org::allbinary::game::physics::FrictionProperties::FrictionProperties { &self.base }
    fn as_FrictionProperties_mut(&mut self) -> &mut crate::org::allbinary::game::physics::FrictionProperties::FrictionProperties { &mut self.base }
}


