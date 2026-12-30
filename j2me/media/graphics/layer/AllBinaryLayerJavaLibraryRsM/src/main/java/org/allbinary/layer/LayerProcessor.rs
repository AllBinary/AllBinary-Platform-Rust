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
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::LayerProcessorInterface::LayerProcessorInterface;
use super::LayerManager::LayerManager;
use super::AllBinaryLayerManager::AllBinaryLayerManager;
use super::AllBinaryLayer::AllBinaryLayer;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct LayerProcessor {
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of LayerProcessor
impl crate::java::lang::JavaCycles::JavaTrace for LayerProcessor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.layerManager, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.layerManager);
    }
}

impl LayerProcessorInterface for LayerProcessor {
    fn getLayerManager(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>>> { Self::getLayerManager(self) }
    fn processAt(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut index: i32) { Self::processAt(self, allBinaryLayerManager, layerInterface, index) }
    fn isProcessorLayer(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) -> bool { Self::isProcessorLayer(self, layerInterface) }
}
impl crate::org::allbinary::layer::BasicLayerProcessorInterface::BasicLayerProcessorInterface for LayerProcessor {
    fn process(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::process(self, allBinaryLayerManager) }
}

impl LayerProcessor {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>>>) -> Self {
        let mut this = Self {
            commonStrings: None,
            layerManager: None,
        };
        this.commonStrings = CommonStrings::getInstance();
        this.layerManager = layerManager.clone();
        this
    }

    pub fn new(mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(layerManager)))))
    }
    

    // throws Exception
    pub fn processAt(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut index: i32) {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    // throws Exception
    pub fn isProcessorLayer(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) -> bool {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    pub fn getLayerManager(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>>> {
        return self.layerManager.clone();
    }
    

    // throws Exception
    pub fn process(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        let mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>>> = { let java_arguments = (); crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn::getLayerManager(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut size: i32 = jcall!(layerManager).getSize();
        for index in (0..size) {
            { let java_arguments = (allBinaryLayerManager.clone(), (jcall!(layerManager).getLayerAt(index.clone())).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class")), index.clone(),); crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn::processAt(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) };
        }
    }
    

    // throws Exception
    pub fn processAtOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn LayerProcessorDyn>>>, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut index: i32) {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_LayerProcessor_mut().commonStrings.clone(); java_field })).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    // throws Exception
    pub fn processOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn LayerProcessorDyn>>>, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        let mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>>> = jcall!(sharedReceiver).getLayerManager();
        let mut size: i32 = jcall!(layerManager).getSize();
        for index in (0..size) {
            { use crate::org::allbinary::game::input::OptimizedGameInputLayerProcessorForCollidableLayer::OptimizedGameInputLayerProcessorForCollidableLayer as InputProcessor; if let Some(input) = crate::java::lang::JavaSelf::java_interface_cast::<InputProcessor,_>(&sharedReceiver) { InputProcessor::processAtOnReference(Some(input), allBinaryLayerManager.clone(), (jcall!(layerManager).getLayerAt(index.clone())).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class")), index.clone()); } else { jcall!(sharedReceiver).processAt(allBinaryLayerManager.clone(), (jcall!(layerManager).getLayerAt(index.clone())).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class")), index.clone()); } };
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn LayerProcessorInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn LayerProcessorInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::BasicLayerProcessorInterface::BasicLayerProcessorInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::BasicLayerProcessorInterface::BasicLayerProcessorInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::LayerProcessorInterface::LayerProcessorInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " LayerProcessor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            commonStrings: None,
            layerManager: None,
        }
    }
}
pub trait LayerProcessorDyn: std::any::Any {
    fn as_LayerProcessor(&self) -> &LayerProcessor;
    fn as_LayerProcessor_mut(&mut self) -> &mut LayerProcessor;
    fn processAt(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut index: i32) { LayerProcessor::processAt(self.as_LayerProcessor_mut(), allBinaryLayerManager, layerInterface, index) }
    fn isProcessorLayer(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) -> bool { LayerProcessor::isProcessorLayer(self.as_LayerProcessor_mut(), layerInterface) }
    fn getLayerManager(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>>> { LayerProcessor::getLayerManager(self.as_LayerProcessor_mut()) }
    fn process(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { LayerProcessor::process(self.as_LayerProcessor_mut(), allBinaryLayerManager) }
}
impl LayerProcessorDyn for LayerProcessor {
    fn as_LayerProcessor(&self) -> &LayerProcessor { self }
    fn as_LayerProcessor_mut(&mut self) -> &mut LayerProcessor { self }
}


