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
// package org.allbinary.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::lang::Exception::*;
use super::AllBinaryLayer::AllBinaryLayer;
use super::LayerManager::LayerManager;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LayerManagerLoggingBase {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of LayerManagerLoggingBase
impl crate::java::lang::JavaCycles::JavaTrace for LayerManagerLoggingBase {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl LayerManagerLoggingBase {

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
    

    // throws Exception
    pub fn append(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) {
    }
    

    pub fn appendAt(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut index: i32) {
    }
    

    pub fn remove(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) {
    }
    

    pub fn removeResult(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut result: bool) {
    }
    

    pub fn clear(&mut self) {
    }
}
pub trait LayerManagerLoggingBaseDyn: std::any::Any {
    fn as_LayerManagerLoggingBase(&self) -> &LayerManagerLoggingBase;
    fn as_LayerManagerLoggingBase_mut(&mut self) -> &mut LayerManagerLoggingBase;
    fn append(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) { LayerManagerLoggingBase::append(self.as_LayerManagerLoggingBase_mut(), layerInterface) }
    fn appendAt(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut index: i32) { LayerManagerLoggingBase::appendAt(self.as_LayerManagerLoggingBase_mut(), layerInterface, index) }
    fn remove(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) { LayerManagerLoggingBase::remove(self.as_LayerManagerLoggingBase_mut(), layerInterface) }
    fn removeResult(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut result: bool) { LayerManagerLoggingBase::removeResult(self.as_LayerManagerLoggingBase_mut(), layerManager, layerInterface, result) }
    fn clear(&mut self) { LayerManagerLoggingBase::clear(self.as_LayerManagerLoggingBase_mut()) }
}
impl LayerManagerLoggingBaseDyn for LayerManagerLoggingBase {
    fn as_LayerManagerLoggingBase(&self) -> &LayerManagerLoggingBase { self }
    fn as_LayerManagerLoggingBase_mut(&mut self) -> &mut LayerManagerLoggingBase { self }
}


