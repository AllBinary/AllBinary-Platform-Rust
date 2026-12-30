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
use crate::org::allbinary::layer::event::LayerManagerEvent::LayerManagerEvent;
use crate::org::allbinary::layer::event::LayerManagerEventHandler::LayerManagerEventHandler;
use crate::java::lang::Exception::*;
use super::LayerManager::LayerManager;
use super::LayerProcessor::LayerProcessor;
use super::AllBinaryLayer::AllBinaryLayer;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct AllBinaryLayerManager {
    pub base: LayerManager,
    pub layerManagerEventHandler: Option<Rc<RefCell<LayerManagerEventHandler>>>,
    pub createLayerManagerEvent: Option<Rc<RefCell<LayerManagerEvent>>>,
    pub deleteLayerManagerEvent: Option<Rc<RefCell<LayerManagerEvent>>>,
    pub basicLayerProcessorArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn>>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AllBinaryLayerManager
impl crate::java::lang::JavaCycles::JavaTrace for AllBinaryLayerManager {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.layerManagerEventHandler, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.createLayerManagerEvent, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.deleteLayerManagerEvent, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicLayerProcessorArray, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.layerManagerEventHandler);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.createLayerManagerEvent);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.deleteLayerManagerEvent);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicLayerProcessorArray);
    }
}


impl AllBinaryLayerManager {
    

    pub fn new_struct() -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct();
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self) {
        let this: &mut Self = self;
    this.base.init_struct({ let java_argument = LayerManagerNoDebug::LayerManagerNoDebug::getInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::LayerManagerLoggingBase::LayerManagerLoggingBaseDyn>>); java_argument });
        this.layerManagerEventHandler = LayerManagerEventHandler::getInstance();
        this.createLayerManagerEvent = LayerManagerEvent::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this)), ({ let java_field = jcall!(this.layerManagerEventHandler).CREATE.clone(); java_field }).clone());
        this.deleteLayerManagerEvent = LayerManagerEvent::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this)), ({ let java_field = jcall!(this.layerManagerEventHandler).DELETE.clone(); java_field }).clone());
        this.basicLayerProcessorArray = vec![None; (0) as usize];
        // super(...) is in the struct literal above
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct();
        this
    }
    

    pub fn getLayerProcessorArray(&mut self) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn>>>> {
        return self.basicLayerProcessorArray.clone();
    }
    

    pub fn setLayerProcessorArray(&mut self, mut layerProcessorArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn>>>>) {
        self.basicLayerProcessorArray = layerProcessorArray.clone();
    }
    

    pub fn log(&mut self) {
        let mut size: i32 = (self.basicLayerProcessorArray.len() as i32).clone();
        for index in (0..size) {
            let mut layerProcessorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn>>> = self.basicLayerProcessorArray[(index) as usize].clone();
        }
    }
    

    // throws Exception
    pub fn append(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) {
        if !{ let java_arguments = (layerInterface.clone(),); crate::org::allbinary::layer::LayerManager::LayerManagerDyn::contains(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) } {
            { let java_arguments = (layerInterface.clone(),); crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn::appendProcessors(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            { let java_arguments = (layerInterface.clone(),); self.base.append(java_arguments.0) };
        }
    }
    

    // throws Exception
    pub fn appendAt(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut index: i32) {
        if !{ let java_arguments = (layerInterface.clone(),); crate::org::allbinary::layer::LayerManager::LayerManagerDyn::contains(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) } {
            { let java_arguments = (layerInterface.clone(),); crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn::appendProcessors(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            { let java_arguments = (layerInterface.clone(), index.clone(),); self.base.appendAt(java_arguments.0, java_arguments.1) };
        }
    }
    

    // throws Exception
    pub fn appendProcessors(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) {
        jcall!(self.createLayerManagerEvent).setLayerInterface(layerInterface.clone());
        jcall!(self.layerManagerEventHandler).fireEvent(self.createLayerManagerEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
        let mut layerProcessorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn>>> = None;
        {
            let mut index: i32 = (self.basicLayerProcessorArray.len() as i32).clone();
            while { index -= 1; index } >= 0 {
            layerProcessorInterface = { let java_value = (self.basicLayerProcessorArray[(index) as usize]).clone(); java_value }.clone();
            if jcall!(layerProcessorInterface).isProcessorLayer(layerInterface.clone()) {
                jcall!({ let receiver = jcall!(layerProcessorInterface).getLayerManager(); receiver }).append(layerInterface.clone());
            }
            }
        }
    }
    

    // throws Exception
    // synchronized
    pub fn remove(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) {
        jcall!(self.deleteLayerManagerEvent).setLayerInterface(layerInterface.clone());
        jcall!(self.layerManagerEventHandler).fireDeleteEvent(self.deleteLayerManagerEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
        let mut layerProcessorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn>>> = None;
        {
            let mut index: i32 = (self.basicLayerProcessorArray.len() as i32).clone();
            while { index -= 1; index } >= 0 {
            layerProcessorInterface = { let java_value = (self.basicLayerProcessorArray[(index) as usize]).clone(); java_value }.clone();
            jcall!({ let receiver = jcall!(layerProcessorInterface).getLayerManager(); receiver }).remove(layerInterface.clone());
            }
        }
        { let java_arguments = (layerInterface.clone(),); self.base.remove(java_arguments.0) };
    }
    

    // throws Exception
    pub fn process(&mut self) {
        let mut layerProcessorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn>>> = None;
        let mut size: i32 = (self.basicLayerProcessorArray.len() as i32).clone();
        for index in (0..size) {
            layerProcessorInterface = { let java_value = (self.basicLayerProcessorArray[(index) as usize]).clone(); java_value }.clone();
            jcall!(layerProcessorInterface).process(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self)));
        }
    }
    

    // throws Exception
    pub fn cleanup(&mut self) {
        let mut layerProcessorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn>>> = None;
        let mut size: i32 = (self.basicLayerProcessorArray.len() as i32).clone();
        for index in (0..size) {
            layerProcessorInterface = { let java_value = (self.basicLayerProcessorArray[(index) as usize]).clone(); java_value }.clone();
            jcall!({ let receiver = jcall!(layerProcessorInterface).getLayerManager(); receiver }).cleanup();
        }
        self.base.cleanup();
    }
    

    // throws Exception
    pub fn processOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn AllBinaryLayerManagerDyn>>>) {
        let mut layerProcessorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn>>> = None;
        let mut size: i32 = (({ let java_field = jcall!(sharedReceiver).as_AllBinaryLayerManager_mut().basicLayerProcessorArray.clone(); java_field }).len() as i32).clone();
        for index in (0..size) {
            layerProcessorInterface = { let java_value = (jcall!(sharedReceiver).as_AllBinaryLayerManager_mut().basicLayerProcessorArray[(index) as usize]).clone(); java_value }.clone();
            { use crate::org::allbinary::game::input::OptimizedGameInputLayerProcessorForCollidableLayer::OptimizedGameInputLayerProcessorForCollidableLayer as InputProcessor; if std::any::Any::type_id(&*jcall!(layerProcessorInterface)) == std::any::TypeId::of::<InputProcessor>() { crate::org::allbinary::layer::LayerProcessor::LayerProcessor::processOnReference(layerProcessorInterface.clone(), sharedReceiver.clone()); } else { jcall!(layerProcessorInterface).process(sharedReceiver.clone()); } };
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryLayerManager LayerManager ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryLayerManager LayerManager ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::LayerManager::LayerManagerDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: LayerManager::default_struct(),
            layerManagerEventHandler: None,
            createLayerManagerEvent: None,
            deleteLayerManagerEvent: None,
            basicLayerProcessorArray: Vec::new(),
        }
    }
}
impl std::ops::Deref for AllBinaryLayerManager {
    type Target = LayerManager;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AllBinaryLayerManager {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait AllBinaryLayerManagerDyn: crate::org::allbinary::layer::LayerManager::LayerManagerDyn {
    fn as_AllBinaryLayerManager(&self) -> &AllBinaryLayerManager;
    fn as_AllBinaryLayerManager_mut(&mut self) -> &mut AllBinaryLayerManager;
    fn getLayerProcessorArray(&mut self) -> Vec<Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn>>>> { AllBinaryLayerManager::getLayerProcessorArray(self.as_AllBinaryLayerManager_mut()) }
    fn setLayerProcessorArray(&mut self, mut layerProcessorArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::layer::LayerProcessor::LayerProcessorDyn>>>>) { AllBinaryLayerManager::setLayerProcessorArray(self.as_AllBinaryLayerManager_mut(), layerProcessorArray) }
    fn log(&mut self) { AllBinaryLayerManager::log(self.as_AllBinaryLayerManager_mut()) }
    fn appendProcessors(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) { AllBinaryLayerManager::appendProcessors(self.as_AllBinaryLayerManager_mut(), layerInterface) }
    fn process(&mut self) { AllBinaryLayerManager::process(self.as_AllBinaryLayerManager_mut()) }
}
impl AllBinaryLayerManagerDyn for AllBinaryLayerManager {
    fn as_AllBinaryLayerManager(&self) -> &AllBinaryLayerManager { self }
    fn as_AllBinaryLayerManager_mut(&mut self) -> &mut AllBinaryLayerManager { self }
}

impl crate::org::allbinary::layer::LayerManager::LayerManagerDyn for AllBinaryLayerManager {
    fn as_LayerManager(&self) -> &crate::org::allbinary::layer::LayerManager::LayerManager { &self.base }
    fn as_LayerManager_mut(&mut self) -> &mut crate::org::allbinary::layer::LayerManager::LayerManager { &mut self.base }
    fn append(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) { Self::append(self, layerInterface) }
    fn appendAt(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut index: i32) { Self::appendAt(self, layerInterface, index) }
    fn remove(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) { Self::remove(self, layerInterface) }
    fn cleanup(&mut self) { Self::cleanup(self) }
}


