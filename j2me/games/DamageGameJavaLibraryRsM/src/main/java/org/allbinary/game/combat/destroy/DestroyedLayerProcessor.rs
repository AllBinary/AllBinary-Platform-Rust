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
// package org.allbinary.game.combat.destroy
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::combat::destroy::event::DestroyEventCircularStaticPool::DestroyEventCircularStaticPool;
use crate::org::allbinary::game::combat::destroy::event::DestroyedEvent::DestroyedEvent;
use crate::org::allbinary::game::combat::destroy::event::DestroyedEventHandler::DestroyedEventHandler;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::layer::BasicLayerProcessor::BasicLayerProcessor;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct DestroyedLayerProcessor {
    pub base: BasicLayerProcessor,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of DestroyedLayerProcessor
impl crate::java::lang::JavaCycles::JavaTrace for DestroyedLayerProcessor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static mut DestroyedLayerProcessor_DESTROYED_LAYER_PROCESSOR: std::cell::LazyCell<Option<Rc<RefCell<dyn crate::org::allbinary::layer::BasicLayerProcessor::BasicLayerProcessorDyn>>>> = std::cell::LazyCell::new(|| crate::org::allbinary::layer::BasicLayerProcessor::BasicLayerProcessor_NULL_LAYER_PROCESSOR.with(Clone::clone).clone());

impl DestroyedLayerProcessor {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: BasicLayerProcessor::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn init() {
        unsafe { *DestroyedLayerProcessor_DESTROYED_LAYER_PROCESSOR = DestroyedLayerProcessor::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::BasicLayerProcessor::BasicLayerProcessorDyn>>) };
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn crate::org::allbinary::layer::BasicLayerProcessor::BasicLayerProcessorDyn>>> {
        return unsafe { DestroyedLayerProcessor_DESTROYED_LAYER_PROCESSOR.clone() }.clone();
    }
    

    // throws Exception
    pub fn process(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = self.getList();
        let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(list)) };
        let mut destroyedEventHandler: Option<Rc<RefCell<DestroyedEventHandler>>> = DestroyedEventHandler::getInstance();
        let mut destroyEventCircularStaticPool: Option<Rc<RefCell<DestroyEventCircularStaticPool>>> = DestroyEventCircularStaticPool::getInstance();
        let mut destroyedEvent: Option<Rc<RefCell<DestroyedEvent>>> = None;
        let mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> = None;
        for index in (0..size) {
            let mut layerInterfaceCanBeNull: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize].clone();
            if !crate::java::lang::JavaSelf::java_is_null(&(layerInterfaceCanBeNull)) {
                layerInterface = { let erased = (layerInterfaceCanBeNull).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>) }) };
                jcall!(allBinaryLayerManager).remove(layerInterface.clone());
                destroyedEvent = { let java_value = (jcall!(destroyEventCircularStaticPool).getInstanceForLayer(layerInterface.clone())).clone(); java_value };
                crate::org::allbinary::game::combat::destroy::event::DestroyedEventHandler::DestroyedEventHandler::fireEventOnReference((destroyedEventHandler).clone(), destroyedEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
                jcall!(layerInterface).release();
            } else {
                let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            }
        }
        { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(list)) };
    }
    

    // throws Exception
    pub fn processOnReference(mut sharedReceiver: Option<Rc<RefCell<DestroyedLayerProcessor>>>, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = { let java_arguments = (); crate::org::allbinary::layer::BasicLayerProcessor::BasicLayerProcessorDyn::getList(jcall!(sharedReceiver)) };
        let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(list)) };
        let mut destroyedEventHandler: Option<Rc<RefCell<DestroyedEventHandler>>> = DestroyedEventHandler::getInstance();
        let mut destroyEventCircularStaticPool: Option<Rc<RefCell<DestroyEventCircularStaticPool>>> = DestroyEventCircularStaticPool::getInstance();
        let mut destroyedEvent: Option<Rc<RefCell<DestroyedEvent>>> = None;
        let mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> = None;
        for index in (0..size) {
            let mut layerInterfaceCanBeNull: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize].clone();
            if !crate::java::lang::JavaSelf::java_is_null(&(layerInterfaceCanBeNull)) {
                layerInterface = { let erased = (layerInterfaceCanBeNull).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>) }) };
                jcall!(allBinaryLayerManager).remove(layerInterface.clone());
                destroyedEvent = { let java_value = (jcall!(destroyEventCircularStaticPool).getInstanceForLayer(layerInterface.clone())).clone(); java_value };
                crate::org::allbinary::game::combat::destroy::event::DestroyedEventHandler::DestroyedEventHandler::fireEventOnReference((destroyedEventHandler).clone(), destroyedEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
                jcall!(layerInterface).release();
            } else {
                let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            }
        }
        { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(list)) };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " DestroyedLayerProcessor BasicLayerProcessor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::BasicLayerProcessor::BasicLayerProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::BasicLayerProcessor::BasicLayerProcessorDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " DestroyedLayerProcessor BasicLayerProcessor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::BasicLayerProcessor::BasicLayerProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::BasicLayerProcessor::BasicLayerProcessorDyn>>));
        }
        this
    }
}
impl std::ops::Deref for DestroyedLayerProcessor {
    type Target = BasicLayerProcessor;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for DestroyedLayerProcessor {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::layer::BasicLayerProcessor::BasicLayerProcessorDyn for DestroyedLayerProcessor {
    fn as_BasicLayerProcessor(&self) -> &crate::org::allbinary::layer::BasicLayerProcessor::BasicLayerProcessor { &self.base }
    fn as_BasicLayerProcessor_mut(&mut self) -> &mut crate::org::allbinary::layer::BasicLayerProcessor::BasicLayerProcessor { &mut self.base }
    fn process(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::process(self, allBinaryLayerManager) }
}


