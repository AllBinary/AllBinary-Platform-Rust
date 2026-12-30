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
// package org.allbinary.game.ai
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence;
use crate::org::allbinary::game::displayable::canvas::CanvasUtil::CanvasUtil;
use crate::org::allbinary::game::input::GameInput::GameInput;
use crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface;
use crate::org::allbinary::game::input::event::GameKeyEventFactory::GameKeyEventFactory;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicAI {
    pub base: ArtificialIntelligence,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub gameKeyEventFactory: Option<Rc<RefCell<GameKeyEventFactory>>>,
    pub ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>,
    pub gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>,
    pub lastKey: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicAI
impl crate::java::lang::JavaCycles::JavaTrace for BasicAI {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameKeyEventFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.ownerLayerInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameInput, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameKeyEventFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.ownerLayerInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameInput);
    }
}

pub static BasicAI_AI_VISITOR: crate::JavaStatic<Option<i32>> = crate::JavaStatic::new(|| jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(2));
pub static BasicAI_ID: crate::JavaStatic<Option<i32>> = crate::JavaStatic::new(|| jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(1));
impl GameKeyEventSourceInterface for BasicAI {
    fn getSourceId(&mut self) -> i32 { Self::getSourceId(self) }
}
impl crate::org::allbinary::ai::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface for BasicAI {
    fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processAI(self, allBinaryLayerManager) }
}
impl crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface for BasicAI {
    fn getId(&mut self) -> i32 { crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence::getId(crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn::as_ArtificialIntelligence_mut(self)) }
}

impl BasicAI {
    

    pub fn new_struct(mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>) -> Self {
        let mut this = Self {
            base: ArtificialIntelligence::new_struct(),
            logUtil: None,
            commonStrings: None,
            gameKeyEventFactory: None,
            ownerLayerInterface: None,
            gameInput: None,
            lastKey: 0,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.gameKeyEventFactory = GameKeyEventFactory::getInstance();
        this.lastKey = -1;
        this.ownerLayerInterface = ownerLayerInterface.clone();
        this.gameInput = gameInput.clone();
        this
    }

    pub fn new(mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(ownerLayerInterface, gameInput)))))
    }
    

    // throws Exception
    pub fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    // throws Exception
    pub fn processKeyAI(&mut self, mut key: i32) {
        if key != -1 {
            { let java_receiver = self.gameInput.clone(); let java_arguments = ({ let java_argument = { let source_id = self.getSourceId(); jcall!(self.gameKeyEventFactory).getInstanceForKeyWithSourceId(source_id, key.clone()) }; java_argument },); jcall!(java_receiver).add(java_arguments.0); };
        }
    }
    

    pub fn setLastKey(&mut self, mut lastKey: i32) {
        self.lastKey = lastKey.clone();
    }
    

    pub fn getLastKey(&mut self) -> i32 {
        return self.lastKey.clone();
    }
    

    pub fn getOwnerLayerInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> {
        return self.ownerLayerInterface.clone();
    }
    

    pub fn getGameInput(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>> {
        return self.gameInput.clone();
    }
    

    pub fn getName(&mut self) -> String {
        return { let java_type: &str = &std::any::type_name::<Self>(); let java_parts: Vec<&str> = java_type.split("::").collect(); if java_parts.len() >= 3 && java_parts[java_parts.len() - 1] == java_parts[java_parts.len() - 2] { java_parts[1..java_parts.len() - 1].join(".") } else { java_type.to_string() } };
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(({ let java_field = jcall!(CommonSeps::getInstance()).NEW_LINE.clone(); java_field }).clone());
        jcall!(stringBuffer).append({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::ai::BasicAI::BasicAIDyn::getName(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument });
        jcall!(stringBuffer).append(String::from(" LastKey: "));
        jcall!(stringBuffer).append({ let java_argument = CanvasUtil::getKeyName({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::ai::BasicAI::BasicAIDyn::getLastKey(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }); java_argument });
        return jcall!(stringBuffer).toString();
    }
    

    pub fn getSourceId(&mut self) -> i32 {
        return 1;
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn GameKeyEventSourceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn GameKeyEventSourceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: ArtificialIntelligence::default_struct(),
            logUtil: None,
            commonStrings: None,
            gameKeyEventFactory: None,
            ownerLayerInterface: None,
            gameInput: None,
            lastKey: 0,
        }
    }
}
impl std::ops::Deref for BasicAI {
    type Target = ArtificialIntelligence;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BasicAI {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait BasicAIDyn: crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn + crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface {
    fn as_BasicAI(&self) -> &BasicAI;
    fn as_BasicAI_mut(&mut self) -> &mut BasicAI;
    fn processKeyAI(&mut self, mut key: i32) { BasicAI::processKeyAI(self.as_BasicAI_mut(), key) }
    fn setLastKey(&mut self, mut lastKey: i32) { BasicAI::setLastKey(self.as_BasicAI_mut(), lastKey) }
    fn getLastKey(&mut self) -> i32 { BasicAI::getLastKey(self.as_BasicAI_mut()) }
    fn getOwnerLayerInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> { BasicAI::getOwnerLayerInterface(self.as_BasicAI_mut()) }
    fn getGameInput(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>> { BasicAI::getGameInput(self.as_BasicAI_mut()) }
    fn getName(&mut self) -> String { BasicAI::getName(self.as_BasicAI_mut()) }
}
impl BasicAIDyn for BasicAI {
    fn as_BasicAI(&self) -> &BasicAI { self }
    fn as_BasicAI_mut(&mut self) -> &mut BasicAI { self }
}

impl crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn for BasicAI {
    fn as_ArtificialIntelligence(&self) -> &crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence { &self.base }
    fn as_ArtificialIntelligence_mut(&mut self) -> &mut crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence { &mut self.base }
    fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processAI(self, allBinaryLayerManager) }
}


