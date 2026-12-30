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
// package org.allbinary.game.ag.ai
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::input::GameInput::GameInput;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::time::GameTickTimeDelayHelper::GameTickTimeDelayHelper;
use crate::org::allbinary::time::GameTickTimeDelayHelperFactory::GameTickTimeDelayHelperFactory;
use crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelper;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::java::lang::Exception::*;
use super::KeyPressesAI::KeyPressesAI;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct MultiKeyPressesAI {
    pub base: KeyPressesAI,
    pub toggleTimeHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub gameTickTimeDelayHelper: Option<Rc<RefCell<GameTickTimeDelayHelper>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of MultiKeyPressesAI
impl crate::java::lang::JavaCycles::JavaTrace for MultiKeyPressesAI {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.toggleTimeHelper, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameTickTimeDelayHelper, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.toggleTimeHelper);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameTickTimeDelayHelper);
    }
}

impl crate::org::allbinary::ai::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface for MultiKeyPressesAI {
    fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processAI(self, allBinaryLayerManager) }
}
impl crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface for MultiKeyPressesAI {
    fn getId(&mut self) -> i32 { crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence::getId(crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn::as_ArtificialIntelligence_mut(self)) }
}

impl MultiKeyPressesAI {
    

    pub fn new_struct(mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(hashtable, ownerLayerInterface, gameInput);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>) {
        let this: &mut Self = self;
    this.base = KeyPressesAI::new_struct(hashtable.clone(), ownerLayerInterface.clone(), gameInput.clone());
        this.toggleTimeHelper = TimeDelayHelper::new(600).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this.gameTickTimeDelayHelper = GameTickTimeDelayHelperFactory::getInstance();
        // super(...) is in the struct literal above
        this.update();
    }

    pub fn new(mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(hashtable, ownerLayerInterface, gameInput);
        this
    }
    

    // throws Exception
    pub fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
    }
    

    // throws Exception
    pub fn update(&mut self) {
        let mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>> = self.getGameInput();
        let mut keys: Vec<Option<i32>> = self.keys.clone();
        let mut size: i32 = (keys.len() as i32).clone();
        if self.isOn() {
            for index in (0..size) {
                let mut key: i32 = ((keys[(index) as usize]).unwrap() as i32);
                if key != -1 {
                    jcall!(gameInput).add({ let java_argument = { let source_id = self.getSourceId(); jcall!(self.gameKeyEventFactory).getInstanceForKeyWithSourceId(source_id, key.clone()) }; java_argument });
                }
            }
        } else {
            for index in (0..size) {
                let mut key: i32 = ((keys[(index) as usize]).unwrap() as i32);
                if key != -1 {
                    jcall!(gameInput).addForRemoval({ let java_argument = { let source_id = self.getSourceId(); jcall!(self.gameKeyEventFactory).getInstanceForKeyWithSourceId(source_id, key.clone()) }; java_argument });
                }
            }
        }
    }
    

    // throws Exception
    pub fn toggle(&mut self) {
        if jcall!(self.toggleTimeHelper).isTime(({ let java_field = jcall!(self.gameTickTimeDelayHelper).startTime.clone(); java_field }).clone()) {
            self.base.toggle();
            self.update();
        }
    }
    

    // throws Exception
    pub fn disable(&mut self) {
        if jcall!(self.toggleTimeHelper).isTime(({ let java_field = jcall!(self.gameTickTimeDelayHelper).startTime.clone(); java_field }).clone()) {
            self.base.disable();
            self.update();
        }
    }
    

    // throws Exception
    pub fn enable(&mut self) {
        if jcall!(self.toggleTimeHelper).isTime(({ let java_field = jcall!(self.gameTickTimeDelayHelper).startTime.clone(); java_field }).clone()) {
            self.base.enable();
            self.update();
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " MultiKeyPressesAI KeyPressesAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ag::ai::KeyPressesAI::KeyPressesAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ag::ai::KeyPressesAI::KeyPressesAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " MultiKeyPressesAI KeyPressesAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ag::ai::KeyPressesAI::KeyPressesAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ag::ai::KeyPressesAI::KeyPressesAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " MultiKeyPressesAI KeyPressesAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " MultiKeyPressesAI KeyPressesAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: KeyPressesAI::default_struct(),
            toggleTimeHelper: None,
            gameTickTimeDelayHelper: None,
        }
    }
}
impl std::ops::Deref for MultiKeyPressesAI {
    type Target = KeyPressesAI;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for MultiKeyPressesAI {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::ag::ai::KeyPressesAI::KeyPressesAIDyn for MultiKeyPressesAI {
    fn as_KeyPressesAI(&self) -> &crate::org::allbinary::game::ag::ai::KeyPressesAI::KeyPressesAI { &self.base }
    fn as_KeyPressesAI_mut(&mut self) -> &mut crate::org::allbinary::game::ag::ai::KeyPressesAI::KeyPressesAI { &mut self.base }
    fn toggle(&mut self) { Self::toggle(self) }
    fn disable(&mut self) { Self::disable(self) }
    fn enable(&mut self) { Self::enable(self) }
}
impl crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn for MultiKeyPressesAI {
    fn as_ArtificialIntelligence(&self) -> &crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence { &self.base.base.base }
    fn as_ArtificialIntelligence_mut(&mut self) -> &mut crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence { &mut self.base.base.base }
    fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processAI(self, allBinaryLayerManager) }
}
impl crate::org::allbinary::game::ai::BasicAI::BasicAIDyn for MultiKeyPressesAI {
    fn as_BasicAI(&self) -> &crate::org::allbinary::game::ai::BasicAI::BasicAI { &self.base.base }
    fn as_BasicAI_mut(&mut self) -> &mut crate::org::allbinary::game::ai::BasicAI::BasicAI { &mut self.base.base }
}
impl crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface for MultiKeyPressesAI {
    fn getSourceId(&mut self) -> i32 { crate::org::allbinary::game::ai::BasicAI::BasicAI::getSourceId(crate::org::allbinary::game::ai::BasicAI::BasicAIDyn::as_BasicAI_mut(self)) }
}


