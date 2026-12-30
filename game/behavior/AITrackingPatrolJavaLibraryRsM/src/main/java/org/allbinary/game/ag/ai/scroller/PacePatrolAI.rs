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
// package org.allbinary.game.ag.ai.scroller
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Canvas::Canvas;
use crate::org::allbinary::direction::Direction::Direction;
use crate::org::allbinary::direction::DirectionCompositeInterface::DirectionCompositeInterface;
use crate::org::allbinary::direction::DirectionFactory::DirectionFactory;
use crate::org::allbinary::game::input::GameInput::GameInput;
use crate::org::allbinary::game::tracking::TrackingEvent::TrackingEvent;
use crate::org::allbinary::game::tracking::TrackingEventHandler::TrackingEventHandler;
use crate::org::allbinary::game::tracking::TrackingEventListenerInterface::TrackingEventListenerInterface;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::layer::LayerInterface::LayerInterface;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::org::allbinary::logic::util::event::EventStrings::EventStrings;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::java::lang::Exception::*;
use super::BasePatrolAI::BasePatrolAI;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct PacePatrolAI {
    pub base: BasePatrolAI,
    pub trackingList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub firingDistance: i32,
    pub isFollowLimitedByTerrain: bool,
}

impl TrackingEventListenerInterface for PacePatrolAI {
    fn onMovement(&mut self, mut trackingEvent: Option<Rc<RefCell<TrackingEvent>>>) { Self::onMovement(self, trackingEvent) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for PacePatrolAI {
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { Self::onEvent(self, eventObject) }
}
impl crate::org::allbinary::ai::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface for PacePatrolAI {
    fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processAI(self, allBinaryLayerManager) }
}
impl crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface for PacePatrolAI {
    fn getId(&mut self) -> i32 { crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence::getId(crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn::as_ArtificialIntelligence_mut(self)) }
}

impl PacePatrolAI {
    

    pub fn new_struct(mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(hashtable, ownerLayerInterface, gameInput);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>) {
        let this: &mut Self = self;
    this.base = BasePatrolAI::new_struct(hashtable.clone(), ownerLayerInterface.clone(), gameInput.clone());
        this.isFollowLimitedByTerrain = false;
        // super(...) is in the struct literal above
        { let java_arguments = (crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this))),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::addListenerInterface(jcall!(TrackingEventHandler::getInstance()), java_arguments.0) };
        this.trackingList = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
    }

    pub fn new(mut hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, mut gameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(hashtable, ownerLayerInterface, gameInput);
        this
    }
    

    // throws Exception
    pub fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        { let java_arguments = (); crate::org::allbinary::game::ag::ai::scroller::BasePatrolAI::BasePatrolAIDyn::update(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::ai::scroller::PacePatrolAI::PacePatrolAIDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut direction: Option<Rc<RefCell<Direction>>> = { let java_arguments = (); crate::org::allbinary::game::ag::ai::scroller::PacePatrolAI::PacePatrolAIDyn::setFiringDirectionForTargetIfInRange(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::ai::scroller::PacePatrolAI::PacePatrolAIDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut directionFactory: Option<Rc<RefCell<DirectionFactory>>> = DirectionFactory::getInstance();
        if match (&direction, &({ let java_field = jcall!(directionFactory).LEFT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            if self.lastKeyDirection != self.base.keyDirection || !self.isFollowLimitedByTerrain {
                { let java_arguments = (crate::javax::microedition::lcdui::Canvas::Canvas_LEFT.with(Clone::clone).clone(),); self.base.processKeyAI(java_arguments.0) };
            }
            self.base.keyDirection = { let java_value = (crate::javax::microedition::lcdui::Canvas::Canvas_LEFT.with(Clone::clone)).clone(); java_value }.clone();
            self.lastKeyDirection = self.base.keyDirection.clone();
            self.base.xTotalDistance = 0;
            { let java_arguments = (crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM1.with(Clone::clone).clone(),); self.base.processKeyAI(java_arguments.0) };
        } else if match (&direction, &({ let java_field = jcall!(directionFactory).RIGHT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            if self.lastKeyDirection != self.base.keyDirection || !self.isFollowLimitedByTerrain {
                { let java_arguments = (crate::javax::microedition::lcdui::Canvas::Canvas_RIGHT.with(Clone::clone).clone(),); self.base.processKeyAI(java_arguments.0) };
            }
            self.base.keyDirection = { let java_value = (crate::javax::microedition::lcdui::Canvas::Canvas_RIGHT.with(Clone::clone)).clone(); java_value }.clone();
            self.lastKeyDirection = self.base.keyDirection.clone();
            self.base.xTotalDistance = 0;
            { let java_arguments = (crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM1.with(Clone::clone).clone(),); self.base.processKeyAI(java_arguments.0) };
        } else {
            { let java_arguments = (self.keyDirection.clone(),); self.base.processKeyAI(java_arguments.0) };
        }
    }
    

    pub fn setFiringDirectionForTargetIfInRange(&mut self) -> Option<Rc<RefCell<Direction>>> {
        let mut directionFactory: Option<Rc<RefCell<DirectionFactory>>> = DirectionFactory::getInstance();
        let mut ownerLayerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> = { let java_arguments = (); crate::org::allbinary::game::ai::BasicAI::BasicAIDyn::getOwnerLayerInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::ai::scroller::PacePatrolAI::PacePatrolAIDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut direction: Option<Rc<RefCell<Direction>>> = ({ let java_field = jcall!(directionFactory).NOT_BORDERED_WITH.clone(); java_field }).clone();
        let mut lastTrackingEvent: Option<Rc<RefCell<TrackingEvent>>> = None;
        let mut lastTrackingLayerInterface: Option<Rc<RefCell<dyn LayerInterface>>> = None;
        let mut directionCompositeInterface: Option<Rc<RefCell<dyn DirectionCompositeInterface>>> = None;
        let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.trackingList)) };
        for index in (0..size) {
            lastTrackingEvent = { let java_value = ({ let java_object = ({ let java_arguments = (0,); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.trackingList), java_arguments.0) }).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<TrackingEvent, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<TrackingEvent>>>>().expect("ClassCastException").clone() }) }).clone(); java_value };
            lastTrackingLayerInterface = { let java_value = (jcall!(lastTrackingEvent).getLayerInterface()).clone(); java_value }.map(|_java_reference| -> Rc<RefCell<dyn LayerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") });
            let mut x: i32 = jcall!(lastTrackingLayerInterface).getXP();
            let mut y: i32 = jcall!(lastTrackingLayerInterface).getYP();
            let mut yDistance: i32 = ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!(ownerLayerInterface)) } - y; java_value }) - { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(ownerLayerInterface)) };
            let mut xDistance: i32 = ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!(ownerLayerInterface)) } - x; java_value }) - { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(ownerLayerInterface)) };
            let mut absXDistance: i32 = (xDistance.clone()).abs();
            let mut absYDistance: i32 = (yDistance.clone()).abs();
            if absYDistance <= 100 {
                if absXDistance < { let java_arguments = (); crate::org::allbinary::game::ag::ai::scroller::PacePatrolAI::PacePatrolAIDyn::getFiringDistance(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::ai::scroller::PacePatrolAI::PacePatrolAIDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } / 2 {
                    directionCompositeInterface = { let reference = ({ let java_arguments = (); crate::org::allbinary::game::ai::BasicAI::BasicAIDyn::getOwnerLayerInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::ag::ai::scroller::PacePatrolAI::PacePatrolAIDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn DirectionCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
                    if xDistance < 0 && match (&jcall!(directionCompositeInterface).getDirection(), &({ let java_field = jcall!(directionFactory).RIGHT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                        direction = { let java_value = (({ let java_field = jcall!(directionFactory).RIGHT.clone(); java_field })).clone(); java_value }.clone();
                    } else if xDistance > 0 && match (&jcall!(directionCompositeInterface).getDirection(), &({ let java_field = jcall!(directionFactory).LEFT.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                        direction = { let java_value = (({ let java_field = jcall!(directionFactory).LEFT.clone(); java_field })).clone(); java_value }.clone();
                    }
                }
            }
        }
        return direction.clone();
    }
    

    pub fn disable(&mut self) {
    }
    

    pub fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
        ForcedLogUtil::log(({ let java_field = jcall!(EventStrings::getInstance()).PERFORMANCE_MESSAGE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    pub fn onMovement(&mut self, mut trackingEvent: Option<Rc<RefCell<TrackingEvent>>>) {
        { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(self.trackingList)) };
        { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(trackingEvent.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(self.trackingList), java_arguments.0) };
    }
    

    pub fn getFiringDistance(&mut self) -> i32 {
        return self.firingDistance.clone();
    }
    

    pub fn setFiringDistance(&mut self, mut firingDistance: i32) {
        self.firingDistance = firingDistance.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn TrackingEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn TrackingEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligenceInterface::ArtificialIntelligenceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::IdentifierInterface::IdentifierInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::tracking::TrackingEventListenerInterface::TrackingEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " PacePatrolAI BasePatrolAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ag::ai::scroller::PacePatrolAI::PacePatrolAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ag::ai::scroller::PacePatrolAI::PacePatrolAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ag::ai::scroller::BasePatrolAI::BasePatrolAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ag::ai::scroller::BasePatrolAI::BasePatrolAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " PacePatrolAI BasePatrolAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ag::ai::scroller::BasePatrolAI::BasePatrolAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ag::ai::scroller::BasePatrolAI::BasePatrolAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " PacePatrolAI BasePatrolAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ai::BasicAI::BasicAIDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " PacePatrolAI BasePatrolAI BasicAI ArtificialIntelligence ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BasePatrolAI::default_struct(),
            trackingList: None,
            firingDistance: 0,
            isFollowLimitedByTerrain: false,
        }
    }
}
impl std::ops::Deref for PacePatrolAI {
    type Target = BasePatrolAI;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for PacePatrolAI {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait PacePatrolAIDyn: crate::org::allbinary::game::ag::ai::scroller::BasePatrolAI::BasePatrolAIDyn {
    fn as_PacePatrolAI(&self) -> &PacePatrolAI;
    fn as_PacePatrolAI_mut(&mut self) -> &mut PacePatrolAI;
    fn setFiringDirectionForTargetIfInRange(&mut self) -> Option<Rc<RefCell<Direction>>> { PacePatrolAI::setFiringDirectionForTargetIfInRange(self.as_PacePatrolAI_mut()) }
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { PacePatrolAI::onEvent(self.as_PacePatrolAI_mut(), eventObject) }
    fn onMovement(&mut self, mut trackingEvent: Option<Rc<RefCell<TrackingEvent>>>) { PacePatrolAI::onMovement(self.as_PacePatrolAI_mut(), trackingEvent) }
    fn getFiringDistance(&mut self) -> i32 { PacePatrolAI::getFiringDistance(self.as_PacePatrolAI_mut()) }
    fn setFiringDistance(&mut self, mut firingDistance: i32) { PacePatrolAI::setFiringDistance(self.as_PacePatrolAI_mut(), firingDistance) }
}
impl PacePatrolAIDyn for PacePatrolAI {
    fn as_PacePatrolAI(&self) -> &PacePatrolAI { self }
    fn as_PacePatrolAI_mut(&mut self) -> &mut PacePatrolAI { self }
}

impl crate::org::allbinary::game::ag::ai::scroller::BasePatrolAI::BasePatrolAIDyn for PacePatrolAI {
    fn as_BasePatrolAI(&self) -> &crate::org::allbinary::game::ag::ai::scroller::BasePatrolAI::BasePatrolAI { &self.base }
    fn as_BasePatrolAI_mut(&mut self) -> &mut crate::org::allbinary::game::ag::ai::scroller::BasePatrolAI::BasePatrolAI { &mut self.base }
    fn disable(&mut self) { Self::disable(self) }
}
impl crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligenceDyn for PacePatrolAI {
    fn as_ArtificialIntelligence(&self) -> &crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence { &self.base.base.base }
    fn as_ArtificialIntelligence_mut(&mut self) -> &mut crate::org::allbinary::ai::ArtificialIntelligence::ArtificialIntelligence { &mut self.base.base.base }
    fn processAI(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processAI(self, allBinaryLayerManager) }
}
impl crate::org::allbinary::game::ai::BasicAI::BasicAIDyn for PacePatrolAI {
    fn as_BasicAI(&self) -> &crate::org::allbinary::game::ai::BasicAI::BasicAI { &self.base.base }
    fn as_BasicAI_mut(&mut self) -> &mut crate::org::allbinary::game::ai::BasicAI::BasicAI { &mut self.base.base }
}
impl crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface for PacePatrolAI {
    fn getSourceId(&mut self) -> i32 { crate::org::allbinary::game::ai::BasicAI::BasicAI::getSourceId(crate::org::allbinary::game::ai::BasicAI::BasicAIDyn::as_BasicAI_mut(self)) }
}


