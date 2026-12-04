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
// package org.allbinary.game.ag.ai.tactical
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Canvas::Canvas;
use crate::org::allbinary::game::ai::BasicAI::BasicAI;
use crate::org::allbinary::game::ag::ai::InputProbability::InputProbability;
use crate::org::allbinary::game::input::GameInput::GameInput;
use crate::org::allbinary::game::rand::MyRandomFactory::MyRandomFactory;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::logic::util::visitor::Visitor::Visitor;
use crate::org::allbinary::time::GameTickTimeDelayHelperFactory::GameTickTimeDelayHelperFactory;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct BasicRandomAI {
    pub base: BasicAI,
    pub i_random: i32,
    pub inputProbability: Option<Rc<RefCell<InputProbability>>>,
    pub visitor: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::visitor::Visitor::VisitorDyn>>>,
    pub keyArray: Vec<i32>,
    pub myRandomFactory: Option<Rc<RefCell<MyRandomFactory>>>,
}

impl crate::org::allbinary::ai::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface for BasicRandomAI {
    fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processAI(self, allBinaryLayerManager) }
}
impl crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface for BasicRandomAI {
    fn getId(&mut self) -> i32 { crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence::getId(crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn::as_ArtificialIntelligence_mut(self)) }
}

impl BasicRandomAI {
    

    pub fn new_struct(mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>, mut inputProbability: Option<Rc<RefCell<InputProbability>>>, mut visitor: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::visitor::Visitor::VisitorDyn>>>) -> Self {
        let mut this = Self {
            base: BasicAI::new_struct(ownerLayerInterface.clone(), gameInput.clone()),
            i_random: 0,
            inputProbability: None,
            visitor: None,
            keyArray: Vec::new(),
            myRandomFactory: None,
        };
        this.i_random = 0;
        this.keyArray = vec![crate::javax::microedition::lcdui::Canvas::Canvas_UP.with(Clone::clone).clone(), crate::javax::microedition::lcdui::Canvas::Canvas_DOWN.with(Clone::clone).clone(), crate::javax::microedition::lcdui::Canvas::Canvas_LEFT.with(Clone::clone).clone(), crate::javax::microedition::lcdui::Canvas::Canvas_RIGHT.with(Clone::clone).clone(), crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM1.with(Clone::clone).clone(), crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM7.with(Clone::clone).clone(), crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM9.with(Clone::clone).clone()];
        this.myRandomFactory = MyRandomFactory::getInstance();
        // super(...) is in the struct literal above
        this.inputProbability = inputProbability.clone();
        this.visitor = visitor.clone();
        this
    }

    pub fn new(mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>, mut inputProbability: Option<Rc<RefCell<InputProbability>>>, mut visitor: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::visitor::Visitor::VisitorDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct(ownerLayerInterface, gameInput, inputProbability, visitor)))))
    }
    

    // throws Exception
    pub fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        if jcall!({ let receiver = jcall!(self.inputProbability).getTimeDelayHelper(); receiver }).isTime(({ let java_field = jcall!(GameTickTimeDelayHelperFactory::getInstance()).startTime.clone(); java_field }).clone()) {
            self.i_random = { let java_value = ({ let java_receiver = self.myRandomFactory.clone(); let java_arguments = ({ let java_argument = jcall!(self.inputProbability).getMax(); java_argument },); let java_result = jcall!(java_receiver).getAbsoluteNextInt(java_arguments.0); java_result }).clone(); java_value };
            let mut repeat: bool = false;
            let mut repeatLikelyhoodIntegerArray: Vec<Option<i32>> = jcall!(self.inputProbability).getRepeatLikelyhoodIntegerArray();
            if ({ let java_value = self.getLastKey() != -1; java_value }) && ({ let java_value = (({ let java_index = self.getLastKey(); repeatLikelyhoodIntegerArray[(java_index) as usize].clone() }).unwrap() as i32); java_value }) >= self.i_random {
                repeat = true;
            }
            if !repeat {
                let mut likelyhoodIntegerArray: Vec<Vec<Option<i32>>> = jcall!(self.inputProbability).getLikelyhoodIntegerArray();
                self.i_random = { let java_value = ({ let java_receiver = self.myRandomFactory.clone(); let java_arguments = ({ let java_argument = jcall!(self.inputProbability).getMax(); java_argument },); let java_result = jcall!(java_receiver).getAbsoluteNextInt(java_arguments.0); java_result }).clone(); java_value };
                let mut size: i32 = (self.keyArray.len() as i32).clone();
                let mut likelyhoodIntegerKeyArray: Vec<Option<i32>> = Vec::new();
                for index in (0..size) {
                    let mut key: i32 = self.keyArray[(index) as usize].clone();
                    likelyhoodIntegerKeyArray = { let java_value = (likelyhoodIntegerArray[(key) as usize]).clone(); java_value }.clone();
                    if (likelyhoodIntegerArray.len() as i32) >= key && !crate::java::lang::JavaSelf::java_is_null(&(likelyhoodIntegerKeyArray[(0) as usize])) {
                        if ({ let java_value = self.i_random >= ((likelyhoodIntegerKeyArray[(0) as usize]).unwrap() as i32); java_value }) && self.i_random < ((likelyhoodIntegerKeyArray[(1) as usize]).unwrap() as i32) {
                            self.setLastKey(key.clone());
                            break;
                        }
                    }
                }
            }
            { use crate::org::allbinary::game::ag::ai::{ThrustAIVisitor::ThrustAIVisitor, LastKeyAIVisitor::LastKeyAIVisitor}; let visitor = (self.visitor).clone(); let kind = std::any::Any::type_id(&*jcall!(visitor)); if kind == std::any::TypeId::of::<ThrustAIVisitor>() { ThrustAIVisitor::visit_current_ai(self); } else if kind == std::any::TypeId::of::<LastKeyAIVisitor>() { LastKeyAIVisitor::visit_current_ai(self); } else { crate::org::allbinary::logic::util::visitor::VisitorInterface::VisitorInterface::visit(&mut *jcall!(visitor), crate::java::lang::JavaSelf::java_box_reference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))))); } };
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
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicRandomAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " BasicRandomAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " BasicRandomAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BasicAI::default_struct(),
            i_random: 0,
            inputProbability: None,
            visitor: None,
            keyArray: Vec::new(),
            myRandomFactory: None,
        }
    }
}
impl std::ops::Deref for BasicRandomAI {
    type Target = BasicAI;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BasicRandomAI {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::ai::BasicAI::BasicAIDyn for BasicRandomAI {
    fn as_BasicAI(&self) -> &crate::org::allbinary::game::ai::BasicAI::BasicAI { &self.base }
    fn as_BasicAI_mut(&mut self) -> &mut crate::org::allbinary::game::ai::BasicAI::BasicAI { &mut self.base }
}
impl crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn for BasicRandomAI {
    fn as_ArtificialIntelligence(&self) -> &crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence { &self.base.base }
    fn as_ArtificialIntelligence_mut(&mut self) -> &mut crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence { &mut self.base.base }
    fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processAI(self, allBinaryLayerManager) }
}
impl crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface for BasicRandomAI {
    fn getSourceId(&mut self) -> i32 { crate::org::allbinary::game::ai::BasicAI::BasicAI::getSourceId(crate::org::allbinary::game::ai::BasicAI::BasicAIDyn::as_BasicAI_mut(self)) }
}


