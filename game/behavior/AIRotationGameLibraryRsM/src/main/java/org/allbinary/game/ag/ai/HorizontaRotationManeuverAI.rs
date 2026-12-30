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
use crate::javax::microedition::lcdui::Canvas::Canvas;
use crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence;
use crate::org::allbinary::ai::ArtificialIntelligenceTransitionInterface::ArtificialIntelligenceTransitionInterface;
use crate::org::allbinary::animation::IndexedAnimation::IndexedAnimation;
use crate::org::allbinary::animation::RotationAnimationInterface::RotationAnimationInterface;
use crate::org::allbinary::animation::RotationAnimationInterfaceCompositeInterface::RotationAnimationInterfaceCompositeInterface;
use crate::org::allbinary::game::ai::BasicAI::BasicAI;
use crate::org::allbinary::game::input::GameInput::GameInput;
use crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityProperties;
use crate::org::allbinary::game::physics::velocity::VelocityInterface::VelocityInterface;
use crate::org::allbinary::game::physics::velocity::VelocityInterfaceCompositeInterface::VelocityInterfaceCompositeInterface;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::math::AngleIncrementInfo::AngleIncrementInfo;
use crate::org::allbinary::util::CircularIndexUtil::CircularIndexUtil;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct HorizontaRotationManeuverAI {
    pub base: BasicAI,
    pub circularIndexUtil: Option<Rc<RefCell<CircularIndexUtil>>>,
    pub currentSpeedDivisor: i32,
    pub rotationAnimationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>>,
    pub baseVelocityInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::physics::velocity::BasicVelocityProperties::BasicVelocityPropertiesDyn>>>,
    pub velocityInterface: Option<Rc<RefCell<dyn VelocityInterface>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of HorizontaRotationManeuverAI
impl crate::java::lang::JavaCycles::JavaTrace for HorizontaRotationManeuverAI {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.circularIndexUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.rotationAnimationInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.baseVelocityInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.velocityInterface, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.circularIndexUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.rotationAnimationInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.baseVelocityInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.velocityInterface);
    }
}

impl ArtificialIntelligenceTransitionInterface for HorizontaRotationManeuverAI {
    fn transition(&mut self) { Self::transition(self) }
}
impl crate::org::allbinary::ai::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface for HorizontaRotationManeuverAI {
    fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processAI(self, allBinaryLayerManager) }
}
impl crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface for HorizontaRotationManeuverAI {
    fn getId(&mut self) -> i32 { Self::getId(self) }
}

impl HorizontaRotationManeuverAI {
    

    pub fn new_struct(mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(ownerLayerInterface, gameInput);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>) {
        let this: &mut Self = self;
    this.base = BasicAI::new_struct(ownerLayerInterface.clone(), gameInput.clone());
        this.circularIndexUtil = CircularIndexUtil::createInstanceAt(10, i32::MAX.clone());
        this.currentSpeedDivisor = 5;
        // super(...) is in the struct literal above
        let mut rotationAnimationInterfaceCompositeInterface: Option<Rc<RefCell<dyn RotationAnimationInterfaceCompositeInterface>>> = { let reference = (this.getOwnerLayerInterface()).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn RotationAnimationInterfaceCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        this.rotationAnimationInterface = { let java_value = (jcall!(rotationAnimationInterfaceCompositeInterface).getRotationAnimationInterface()).clone(); java_value }.map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::animation::IndexedAnimation::IndexedAnimationDyn>>);
        let mut velocityInterfaceCompositeInterface: Option<Rc<RefCell<dyn VelocityInterfaceCompositeInterface>>> = { let reference = (this.getOwnerLayerInterface()).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn VelocityInterfaceCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        this.baseVelocityInterface = { let java_value = (jcall!(velocityInterfaceCompositeInterface).getVelocityProperties()).clone(); java_value };
        this.velocityInterface = { let reference = (this.baseVelocityInterface).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn VelocityInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        let mut rotationAnimationInterface: Option<Rc<RefCell<dyn RotationAnimationInterface>>> = { let reference = (this.rotationAnimationInterface).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn RotationAnimationInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        let mut angleIncrementInfo: Option<Rc<RefCell<AngleIncrementInfo>>> = jcall!(jcall!(rotationAnimationInterface).getAngleInfoP()).getAngleIncrementInfo();
        jcall!(rotationAnimationInterfaceCompositeInterface).setFrame(((({ let java_field = jcall!(angleIncrementInfo).RIGHT_FRAME.clone(); java_field })).unwrap() as i32));
    }

    pub fn new(mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(ownerLayerInterface, gameInput);
        this
    }
    

    pub fn transition(&mut self) {
        let mut rotationAnimationInterface: Option<Rc<RefCell<dyn RotationAnimationInterface>>> = { let reference = (self.rotationAnimationInterface).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn RotationAnimationInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        let mut angleIncrementInfo: Option<Rc<RefCell<AngleIncrementInfo>>> = jcall!(jcall!(rotationAnimationInterface).getAngleInfoP()).getAngleIncrementInfo();
        let mut rotationAnimationInterfaceCompositeInterface: Option<Rc<RefCell<dyn RotationAnimationInterfaceCompositeInterface>>> = { let reference = (self.getOwnerLayerInterface()).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn RotationAnimationInterfaceCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        jcall!(rotationAnimationInterfaceCompositeInterface).setFrame(((({ let java_field = jcall!(angleIncrementInfo).RIGHT_FRAME.clone(); java_field })).unwrap() as i32));
        let mut allbinaryLayer: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> = self.getOwnerLayerInterface();
        { let java_receiver = allbinaryLayer.clone(); let java_arguments = ({ let java_argument = jcall!(allbinaryLayer).getXP(); java_argument }, 1, { let java_argument = jcall!(allbinaryLayer).getZP(); java_argument },); jcall!(java_receiver).setPosition(java_arguments.0, java_arguments.1, java_arguments.2); };
    }
    

    // throws Exception
    pub fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        let mut rotationAnimationInterface: Option<Rc<RefCell<dyn RotationAnimationInterface>>> = ({ let reference = (self.rotationAnimationInterface).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn RotationAnimationInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) });
        let mut angleIncrementInfo: Option<Rc<RefCell<AngleIncrementInfo>>> = jcall!(jcall!(rotationAnimationInterface).getAngleInfoP()).getAngleIncrementInfo();
        let mut frame: i32 = jcall!(self.rotationAnimationInterface).getFrame();
        let mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> = self.getOwnerLayerInterface();
        if ({ let java_value = ({ let java_value = jcall!(ownerLayerInterface).getXP(); java_value }) - jcall!(ownerLayerInterface).getWidth() <= 0; java_value }) && frame == ((({ let java_field = jcall!(angleIncrementInfo).LEFT_FRAME.clone(); java_field })).unwrap() as i32) {
            self.reverse();
            self.drop();
        }
        let mut displayInfo: Option<Rc<RefCell<DisplayInfoSingleton>>> = DisplayInfoSingleton::getInstance();
        if ({ let java_value = ({ let java_value = ({ let java_value = jcall!(ownerLayerInterface).getX2(); java_value }) + jcall!(ownerLayerInterface).getWidth(); java_value }) > jcall!(displayInfo).getLastWidth(); java_value }) && frame == ((({ let java_field = jcall!(angleIncrementInfo).RIGHT_FRAME.clone(); java_field })).unwrap() as i32) {
            self.reverse();
            self.accelerate();
            self.drop();
        }
        let mut index: i32 = jcall!(self.circularIndexUtil).getIndex();
        if index % self.currentSpeedDivisor == 0 && index % 2 == 0 {
            { let java_arguments = (crate::javax::microedition::lcdui::Canvas::Canvas_UP.with(Clone::clone).clone(),); self.base.processKeyAI(java_arguments.0) };
            { let java_receiver = self.velocityInterface.clone(); let java_arguments = (jcall!(self.velocityInterface).getMaxForwardVelocity() / self.currentSpeedDivisor,); jcall!(java_receiver).limitMaxXYVelocity(java_arguments.0); };
        }
        jcall!(self.circularIndexUtil).next();
        if frame == ((({ let java_field = jcall!(angleIncrementInfo).LEFT_FRAME.clone(); java_field })).unwrap() as i32) {
            { let java_arguments = (crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM0.with(Clone::clone).clone(),); self.base.processKeyAI(java_arguments.0) };
        } else if frame == ((({ let java_field = jcall!(angleIncrementInfo).RIGHT_FRAME.clone(); java_field })).unwrap() as i32) {
            { let java_arguments = (crate::javax::microedition::lcdui::Canvas::Canvas_KEY_POUND.with(Clone::clone).clone(),); self.base.processKeyAI(java_arguments.0) };
        }
    }
    

    pub fn reverse(&mut self) {
        let mut rotationAnimationInterface: Option<Rc<RefCell<dyn RotationAnimationInterface>>> = { let reference = (self.rotationAnimationInterface).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn RotationAnimationInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        let mut angleIncrementInfo: Option<Rc<RefCell<AngleIncrementInfo>>> = jcall!(jcall!(rotationAnimationInterface).getAngleInfoP()).getAngleIncrementInfo();
        let mut frame: i32 = jcall!(self.rotationAnimationInterface).getFrame();
        if frame == ((({ let java_field = jcall!(angleIncrementInfo).LEFT_FRAME.clone(); java_field })).unwrap() as i32) {
            let mut rotationAnimationInterfaceCompositeInterface: Option<Rc<RefCell<dyn RotationAnimationInterfaceCompositeInterface>>> = { let reference = (self.getOwnerLayerInterface()).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn RotationAnimationInterfaceCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
            jcall!(rotationAnimationInterfaceCompositeInterface).setFrame(((({ let java_field = jcall!(angleIncrementInfo).RIGHT_FRAME.clone(); java_field })).unwrap() as i32));
            jcall!(self.baseVelocityInterface).as_BasicVelocityProperties_mut().zero();
        } else if frame == ((({ let java_field = jcall!(angleIncrementInfo).RIGHT_FRAME.clone(); java_field })).unwrap() as i32) {
            let mut rotationAnimationInterfaceCompositeInterface: Option<Rc<RefCell<dyn RotationAnimationInterfaceCompositeInterface>>> = { let reference = (self.getOwnerLayerInterface()).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn RotationAnimationInterfaceCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
            jcall!(rotationAnimationInterfaceCompositeInterface).setFrame(((({ let java_field = jcall!(angleIncrementInfo).LEFT_FRAME.clone(); java_field })).unwrap() as i32));
            jcall!(self.baseVelocityInterface).as_BasicVelocityProperties_mut().zero();
        }
    }
    

    pub fn accelerate(&mut self) {
        if self.currentSpeedDivisor > 1 {
            self.currentSpeedDivisor -= 1;
        }
    }
    

    pub fn drop(&mut self) {
        let mut displayInfo: Option<Rc<RefCell<DisplayInfoSingleton>>> = DisplayInfoSingleton::getInstance();
        let mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> = self.getOwnerLayerInterface();
        let mut y: i32 = jcall!(ownerLayerInterface).getYP();
        if ({ let java_value = ({ let java_value = jcall!(ownerLayerInterface).getY2(); java_value }) + jcall!(ownerLayerInterface).getHeight(); java_value }) > jcall!(displayInfo).getLastHeight() {
            y = 0;
        } else {
            y += jcall!(ownerLayerInterface).getHeight() + 1;
        }
        { let java_receiver = ownerLayerInterface.clone(); let java_arguments = ({ let java_argument = jcall!(ownerLayerInterface).getXP(); java_argument }, y.clone(), { let java_argument = jcall!(ownerLayerInterface).getZP(); java_argument },); jcall!(java_receiver).setPosition(java_arguments.0, java_arguments.1, java_arguments.2); };
    }
    

    pub fn getId(&mut self) -> i32 {
        return crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence_AI_ID.with(Clone::clone).clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn ArtificialIntelligenceTransitionInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn ArtificialIntelligenceTransitionInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " HorizontaRotationManeuverAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " HorizontaRotationManeuverAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " HorizontaRotationManeuverAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BasicAI::default_struct(),
            circularIndexUtil: None,
            currentSpeedDivisor: 0,
            rotationAnimationInterface: None,
            baseVelocityInterface: None,
            velocityInterface: None,
        }
    }
}
impl std::ops::Deref for HorizontaRotationManeuverAI {
    type Target = BasicAI;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for HorizontaRotationManeuverAI {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn for HorizontaRotationManeuverAI {
    fn as_ArtificialIntelligence(&self) -> &crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence { &self.base.base }
    fn as_ArtificialIntelligence_mut(&mut self) -> &mut crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence { &mut self.base.base }
    fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processAI(self, allBinaryLayerManager) }
    fn getId(&mut self) -> i32 { Self::getId(self) }
}
impl crate::org::allbinary::game::ai::BasicAI::BasicAIDyn for HorizontaRotationManeuverAI {
    fn as_BasicAI(&self) -> &crate::org::allbinary::game::ai::BasicAI::BasicAI { &self.base }
    fn as_BasicAI_mut(&mut self) -> &mut crate::org::allbinary::game::ai::BasicAI::BasicAI { &mut self.base }
}
impl crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface for HorizontaRotationManeuverAI {
    fn getSourceId(&mut self) -> i32 { crate::org::allbinary::game::ai::BasicAI::BasicAI::getSourceId(crate::org::allbinary::game::ai::BasicAI::BasicAIDyn::as_BasicAI_mut(self)) }
}


