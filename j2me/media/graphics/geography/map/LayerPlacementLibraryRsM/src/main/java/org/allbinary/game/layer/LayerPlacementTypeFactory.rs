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
use crate::org::allbinary::direction::DirectionFactory::DirectionFactory;
use super::LayerPlacementType::LayerPlacementType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LayerPlacementTypeFactory {
    pub MAP: Option<Rc<RefCell<LayerPlacementType>>>,
    pub LEFT: Option<Rc<RefCell<LayerPlacementType>>>,
    pub DOWN: Option<Rc<RefCell<LayerPlacementType>>>,
    pub UP: Option<Rc<RefCell<LayerPlacementType>>>,
    pub RIGHT: Option<Rc<RefCell<LayerPlacementType>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of LayerPlacementTypeFactory
impl crate::java::lang::JavaCycles::JavaTrace for LayerPlacementTypeFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.MAP, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LEFT, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.DOWN, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.UP, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.RIGHT, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.MAP);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LEFT);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.DOWN);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.UP);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.RIGHT);
    }
}

pub static LayerPlacementTypeFactory_instance: crate::JavaStatic<Option<Rc<RefCell<LayerPlacementTypeFactory>>>> = crate::JavaStatic::new(|| LayerPlacementTypeFactory::new());

impl LayerPlacementTypeFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            MAP: None,
            LEFT: None,
            DOWN: None,
            UP: None,
            RIGHT: None,
        };
        this.MAP = LayerPlacementType::new(i32::MAX.clone());
        this.LEFT = LayerPlacementType::new(jcall!(({ let java_field = jcall!(DirectionFactory::getInstance()).LEFT.clone(); java_field })).getValue());
        this.DOWN = LayerPlacementType::new(jcall!(({ let java_field = jcall!(DirectionFactory::getInstance()).DOWN.clone(); java_field })).getValue());
        this.UP = LayerPlacementType::new(jcall!(({ let java_field = jcall!(DirectionFactory::getInstance()).UP.clone(); java_field })).getValue());
        this.RIGHT = LayerPlacementType::new(jcall!(({ let java_field = jcall!(DirectionFactory::getInstance()).RIGHT.clone(); java_field })).getValue());
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<LayerPlacementTypeFactory>>> {
        return LayerPlacementTypeFactory_instance.with(Clone::clone).clone();
    }
}

