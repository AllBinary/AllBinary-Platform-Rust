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
use crate::org::allbinary::game::ai::BasicAI::BasicAI;
use crate::org::allbinary::game::input::GameInput::GameInput;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ScrollOverImmediateAI {
    pub base: BasicAI,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ScrollOverImmediateAI
impl crate::java::lang::JavaCycles::JavaTrace for ScrollOverImmediateAI {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

impl crate::org::allbinary::ai::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface for ScrollOverImmediateAI {
    fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processAI(self, allBinaryLayerManager) }
}
impl crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface for ScrollOverImmediateAI {
    fn getId(&mut self) -> i32 { crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence::getId(crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn::as_ArtificialIntelligence_mut(self)) }
}

impl ScrollOverImmediateAI {
    pub fn process_current_layer(owner: &mut dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn) {
        let mut x: i32 = owner.getXP();
        let mut y: i32 = owner.getYP();
        let mut x2: i32 = owner.getX2();
        let mut y2: i32 = owner.getY2();
        let mut width: i32 = owner.getWidth();
        let mut height: i32 = owner.getHeight();
        let mut displayInfo: Option<Rc<RefCell<DisplayInfoSingleton>>> = DisplayInfoSingleton::getInstance();
        if x2 > jcall!(displayInfo).getLastWidth() {
            { let java_arguments = (0, y.clone(), { let java_argument = owner.getZP(); java_argument },); owner.setPosition(java_arguments.0, java_arguments.1, java_arguments.2); };
        }
        if y2 > jcall!(displayInfo).getLastHeight() {
            { let java_arguments = (x.clone(), 0, { let java_argument = owner.getZP(); java_argument },); owner.setPosition(java_arguments.0, java_arguments.1, java_arguments.2); };
        }
        if x < 0 {
            { let java_arguments = ({ let java_argument = jcall!(displayInfo).getLastWidth() - width; java_argument }, y.clone(), { let java_argument = owner.getZP(); java_argument },); owner.setPosition(java_arguments.0, java_arguments.1, java_arguments.2); };
        }
        if y < 0 {
            { let java_arguments = (x.clone(), { let java_argument = jcall!(displayInfo).getLastHeight() - height; java_argument }, { let java_argument = owner.getZP(); java_argument },); owner.setPosition(java_arguments.0, java_arguments.1, java_arguments.2); };
        }

    }

    

    pub fn new_struct(mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>) -> Self {
        let mut this = Self {
            base: BasicAI::new_struct(ownerLayerInterface.clone(), gameInput.clone()),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(ownerLayerInterface, gameInput)))))
    }
    

    // throws Exception
    pub fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        let mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> = self.getOwnerLayerInterface();
        let mut x: i32 = jcall!(ownerLayerInterface).getXP();
        let mut y: i32 = jcall!(ownerLayerInterface).getYP();
        let mut x2: i32 = jcall!(ownerLayerInterface).getX2();
        let mut y2: i32 = jcall!(ownerLayerInterface).getY2();
        let mut width: i32 = jcall!(ownerLayerInterface).getWidth();
        let mut height: i32 = jcall!(ownerLayerInterface).getHeight();
        let mut displayInfo: Option<Rc<RefCell<DisplayInfoSingleton>>> = DisplayInfoSingleton::getInstance();
        if x2 > jcall!(displayInfo).getLastWidth() {
            { let java_receiver = ownerLayerInterface.clone(); let java_arguments = (0, y.clone(), { let java_argument = jcall!(ownerLayerInterface).getZP(); java_argument },); jcall!(java_receiver).setPosition(java_arguments.0, java_arguments.1, java_arguments.2); };
        }
        if y2 > jcall!(displayInfo).getLastHeight() {
            { let java_receiver = ownerLayerInterface.clone(); let java_arguments = (x.clone(), 0, { let java_argument = jcall!(ownerLayerInterface).getZP(); java_argument },); jcall!(java_receiver).setPosition(java_arguments.0, java_arguments.1, java_arguments.2); };
        }
        if x < 0 {
            { let java_receiver = ownerLayerInterface.clone(); let java_arguments = ({ let java_argument = jcall!(displayInfo).getLastWidth() - width; java_argument }, y.clone(), { let java_argument = jcall!(ownerLayerInterface).getZP(); java_argument },); jcall!(java_receiver).setPosition(java_arguments.0, java_arguments.1, java_arguments.2); };
        }
        if y < 0 {
            { let java_receiver = ownerLayerInterface.clone(); let java_arguments = (x.clone(), { let java_argument = jcall!(displayInfo).getLastHeight() - height; java_argument }, { let java_argument = jcall!(ownerLayerInterface).getZP(); java_argument },); jcall!(java_receiver).setPosition(java_arguments.0, java_arguments.1, java_arguments.2); };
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
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ScrollOverImmediateAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " ScrollOverImmediateAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " ScrollOverImmediateAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BasicAI::default_struct(),
        }
    }
}
impl std::ops::Deref for ScrollOverImmediateAI {
    type Target = BasicAI;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ScrollOverImmediateAI {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn for ScrollOverImmediateAI {
    fn as_ArtificialIntelligence(&self) -> &crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence { &self.base.base }
    fn as_ArtificialIntelligence_mut(&mut self) -> &mut crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence { &mut self.base.base }
    fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processAI(self, allBinaryLayerManager) }
}
impl crate::org::allbinary::game::ai::BasicAI::BasicAIDyn for ScrollOverImmediateAI {
    fn as_BasicAI(&self) -> &crate::org::allbinary::game::ai::BasicAI::BasicAI { &self.base }
    fn as_BasicAI_mut(&mut self) -> &mut crate::org::allbinary::game::ai::BasicAI::BasicAI { &mut self.base }
}
impl crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface for ScrollOverImmediateAI {
    fn getSourceId(&mut self) -> i32 { crate::org::allbinary::game::ai::BasicAI::BasicAI::getSourceId(crate::org::allbinary::game::ai::BasicAI::BasicAIDyn::as_BasicAI_mut(self)) }
}


