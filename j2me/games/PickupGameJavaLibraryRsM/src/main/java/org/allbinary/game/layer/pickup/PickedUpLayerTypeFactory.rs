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
// package org.allbinary.game.layer.pickup
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use super::PickedUpLayerType::PickedUpLayerType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct PickedUpLayerTypeFactory {
    pub NONE: Option<Rc<RefCell<PickedUpLayerType>>>,
    pub BEAM: Option<Rc<RefCell<PickedUpLayerType>>>,
    pub MINE: Option<Rc<RefCell<PickedUpLayerType>>>,
    pub PROJECTILE: Option<Rc<RefCell<PickedUpLayerType>>>,
    pub ENHANCEMENT: Option<Rc<RefCell<PickedUpLayerType>>>,
    pub MORPH: Option<Rc<RefCell<PickedUpLayerType>>>,
    pub PART: Option<Rc<RefCell<PickedUpLayerType>>>,
    pub HEAL: Option<Rc<RefCell<PickedUpLayerType>>>,
    pub LIFE: Option<Rc<RefCell<PickedUpLayerType>>>,
    pub POINTS: Option<Rc<RefCell<PickedUpLayerType>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PickedUpLayerTypeFactory
impl crate::java::lang::JavaCycles::JavaTrace for PickedUpLayerTypeFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NONE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.BEAM, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MINE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.PROJECTILE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ENHANCEMENT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MORPH, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.PART, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.HEAL, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LIFE, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.POINTS, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NONE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.BEAM);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MINE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.PROJECTILE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ENHANCEMENT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MORPH);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.PART);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.HEAL);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LIFE);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.POINTS);
    }
}

pub static PickedUpLayerTypeFactory_instance: crate::JavaStatic<Option<Rc<RefCell<PickedUpLayerTypeFactory>>>> = crate::JavaStatic::new(|| PickedUpLayerTypeFactory::new());

impl PickedUpLayerTypeFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            NONE: None,
            BEAM: None,
            MINE: None,
            PROJECTILE: None,
            ENHANCEMENT: None,
            MORPH: None,
            PART: None,
            HEAL: None,
            LIFE: None,
            POINTS: None,
        };
        this.NONE = PickedUpLayerType::new({ let java_argument = ({ let java_field = jcall!(StringUtil::getInstance()).NULL_STRING.clone(); java_field }).clone(); java_argument });
        this.BEAM = PickedUpLayerType::new(String::from("BEAM"));
        this.MINE = PickedUpLayerType::new(String::from("MINE"));
        this.PROJECTILE = PickedUpLayerType::new(String::from("PROJECTILE"));
        this.ENHANCEMENT = PickedUpLayerType::new(String::from("Enhancement"));
        this.MORPH = PickedUpLayerType::new(String::from("Morph"));
        this.PART = PickedUpLayerType::new(String::from("Part"));
        this.HEAL = PickedUpLayerType::new(String::from("Heal"));
        this.LIFE = PickedUpLayerType::new(String::from("Life"));
        this.POINTS = PickedUpLayerType::new(String::from("Points"));
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<PickedUpLayerTypeFactory>>> {
        return PickedUpLayerTypeFactory_instance.with(Clone::clone).clone();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            NONE: None,
            BEAM: None,
            MINE: None,
            PROJECTILE: None,
            ENHANCEMENT: None,
            MORPH: None,
            PART: None,
            HEAL: None,
            LIFE: None,
            POINTS: None,
        }
    }
}

