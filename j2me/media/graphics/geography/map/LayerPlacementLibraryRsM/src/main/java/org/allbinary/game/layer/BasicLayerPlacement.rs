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
use super::LayerPlacementType::LayerPlacementType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicLayerPlacement {
    pub layerType: Option<Rc<RefCell<LayerPlacementType>>>,
    pub width: i32,
    pub height: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicLayerPlacement
impl crate::java::lang::JavaCycles::JavaTrace for BasicLayerPlacement {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.layerType, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.layerType);
    }
}


impl BasicLayerPlacement {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut layerType: Option<Rc<RefCell<LayerPlacementType>>>, mut width: i32, mut height: i32) -> Self {
        let mut this = Self {
            layerType: None,
            width: 0,
            height: 0,
        };
        this.layerType = layerType.clone();
        this.width = width.clone();
        this.height = height.clone();
        this
    }

    pub fn new(mut layerType: Option<Rc<RefCell<LayerPlacementType>>>, mut width: i32, mut height: i32) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(layerType, width, height))))
    }
    

    pub fn getWidth(&mut self) -> i32 {
        return self.width.clone();
    }
    

    pub fn getHeight(&mut self) -> i32 {
        return self.height.clone();
    }
    

    pub fn getLayerType(&mut self) -> Option<Rc<RefCell<LayerPlacementType>>> {
        return self.layerType.clone();
    }
    

    pub fn setLayerType(&mut self, mut layerType: Option<Rc<RefCell<LayerPlacementType>>>) {
        self.layerType = layerType.clone();
    }
}
pub trait BasicLayerPlacementDyn: std::any::Any {
    fn as_BasicLayerPlacement(&self) -> &BasicLayerPlacement;
    fn as_BasicLayerPlacement_mut(&mut self) -> &mut BasicLayerPlacement;
    fn getWidth(&mut self) -> i32 { BasicLayerPlacement::getWidth(self.as_BasicLayerPlacement_mut()) }
    fn getHeight(&mut self) -> i32 { BasicLayerPlacement::getHeight(self.as_BasicLayerPlacement_mut()) }
    fn getLayerType(&mut self) -> Option<Rc<RefCell<LayerPlacementType>>> { BasicLayerPlacement::getLayerType(self.as_BasicLayerPlacement_mut()) }
    fn setLayerType(&mut self, mut layerType: Option<Rc<RefCell<LayerPlacementType>>>) { BasicLayerPlacement::setLayerType(self.as_BasicLayerPlacement_mut(), layerType) }
}
impl BasicLayerPlacementDyn for BasicLayerPlacement {
    fn as_BasicLayerPlacement(&self) -> &BasicLayerPlacement { self }
    fn as_BasicLayerPlacement_mut(&mut self) -> &mut BasicLayerPlacement { self }
}


