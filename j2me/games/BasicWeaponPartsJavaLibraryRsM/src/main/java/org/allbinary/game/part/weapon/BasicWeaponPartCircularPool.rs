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
// package org.allbinary.game.part.weapon
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::combat::weapon::WeaponProperties::WeaponProperties;
use crate::org::allbinary::game::score::ScoreableInterface::ScoreableInterface;
use crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationship;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::java::lang::Exception::*;
use super::BasicWeaponPart::BasicWeaponPart;
use super::BasicWeaponPartFactoryInterface::BasicWeaponPartFactoryInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicWeaponPartCircularPool {
    pub basicWeaponPart: Option<Rc<RefCell<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicWeaponPartCircularPool
impl crate::java::lang::JavaCycles::JavaTrace for BasicWeaponPartCircularPool {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicWeaponPart, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicWeaponPart);
    }
}

pub static BasicWeaponPartCircularPool_NULL_BASIC_WEAPON_PART_CIRCULAR_POOL: crate::JavaStatic<Option<Rc<RefCell<BasicWeaponPartCircularPool>>>> = crate::JavaStatic::new(|| BasicWeaponPartCircularPool::new());

impl BasicWeaponPartCircularPool {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            basicWeaponPart: None,
        };
        this.basicWeaponPart = crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPart_NULL_BASIC_WEAPON_PART.with(Clone::clone).clone();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    // throws Exception
    pub fn init(&mut self, mut basicWeaponPartFactoryInterface: Option<Rc<RefCell<dyn BasicWeaponPartFactoryInterface>>>) {
        self.basicWeaponPart = { let java_value = (jcall!(basicWeaponPartFactoryInterface).getInstance()).clone(); java_value };
    }
    

    // throws Exception
    // synchronized
    pub fn getInstance(&mut self, mut sourceLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut weaponProperties: Option<Rc<RefCell<WeaponProperties>>>, mut scoreableInterface: Option<Rc<RefCell<dyn ScoreableInterface>>>, mut relativeRelationship: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::part::weapon::BasicWeaponPart::BasicWeaponPartDyn>>> {
        jcall!(self.basicWeaponPart).init(sourceLayerInterface.clone(), weaponProperties.clone(), scoreableInterface.clone(), relativeRelationship.clone());
        return self.basicWeaponPart.clone();
    }
}

