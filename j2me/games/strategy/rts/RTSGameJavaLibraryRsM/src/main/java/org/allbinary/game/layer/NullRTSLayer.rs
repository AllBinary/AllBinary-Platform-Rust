// 
// AllBinary Open License Version 1 
// Copyright (c) 2025 AllBinary 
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
// package org.allbinary.game.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHud;
use crate::org::allbinary::game::combat::destroy::event::DestroyedEvent::DestroyedEvent;
use crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput;
use crate::org::allbinary::game::input::form::NullRTSFormInputFactory::NullRTSFormInputFactory;
use crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInput;
use crate::org::allbinary::game::layer::capital::Capital::Capital;
use crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionForm;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::org::allbinary::media::audio::Sound::Sound;
use crate::java::lang::Exception::*;
use crate::java::lang::RuntimeException::*;
use super::NullPathFindingLayer::NullPathFindingLayer;
use super::RTSPlayerLayerInterface::RTSPlayerLayerInterface;
use super::PlayerOwnedRTSLayers::PlayerOwnedRTSLayers;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct NullRTSLayer {
    pub base: NullPathFindingLayer,
}

pub static NullRTSLayer_NULL_RTS_LAYER: crate::JavaStatic<Option<Rc<RefCell<NullRTSLayer>>>> = crate::JavaStatic::new(|| NullRTSLayer::new());
impl RTSPlayerLayerInterface for NullRTSLayer {
    fn getCapital(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::capital::Capital::CapitalDyn>>> { Self::getCapital(self) }
    fn getRTSFormInput(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>>> { Self::getRTSFormInput(self) }
    fn add(&mut self, mut sound: Option<Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>>) { Self::add(self, sound) }
    fn getPlayerOwnedRTSLayers(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::PlayerOwnedRTSLayers::PlayerOwnedRTSLayersDyn>>> { Self::getPlayerOwnedRTSLayers(self) }
    fn implmentsArtificialIntelligenceCompositeInterface(&mut self) -> bool { Self::implmentsArtificialIntelligenceCompositeInterface(self) }
}
impl crate::org::allbinary::game::layer::PathFindingLayerInterface::PathFindingLayerInterface for NullRTSLayer {
    fn getEndGeographicMapCellPositionList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getEndGeographicMapCellPositionList(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn shouldHandleStartSameAsEnd(&mut self) -> bool { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::shouldHandleStartSameAsEnd(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn getGeographicMapCellPositionArea(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::GeographicMapCellPositionAreaBase::GeographicMapCellPositionAreaBaseDyn>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getGeographicMapCellPositionArea(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn getHudPaintable(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getHudPaintable(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn handleCost(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::PathFindingLayerInterface::PathFindingLayerInterface>>>) { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::handleCost(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self), p1) }
    fn getParentLayer(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::PathFindingLayerInterface::PathFindingLayerInterface>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getParentLayer(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn getRTSLayer2LogHelper(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer2LogHelper::RTSLayer2LogHelperDyn>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getRTSLayer2LogHelper(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn setTarget(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::PathFindingLayerInterface::PathFindingLayerInterface>>>) { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::setTarget(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self), p1) }
}
impl crate::org::allbinary::layer::NamedInterface::NamedInterface for NullRTSLayer {
    fn getName(&mut self) -> String { Self::getName(self) }
}
impl crate::org::allbinary::game::identification::GroupInterfaceCompositeInterface::GroupInterfaceCompositeInterface for NullRTSLayer {
    fn getGroupInterface(&mut self) -> Vec<Option<Rc<RefCell<crate::org::allbinary::game::identification::Group::Group>>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getGroupInterface(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
}
impl crate::org::allbinary::game::layer::waypoint::WaypointLayerInterface::WaypointLayerInterface for NullRTSLayer {
    fn init(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::media::graphics::geography::map::GeographicMapCellHistory::GeographicMapCellHistory>>>, p2: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::init(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self), p1, p2) }
    fn getMoveOutOfBuildAreaPath(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getMoveOutOfBuildAreaPath(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self), p1) }
    fn setClosestGeographicMapCellHistory(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::setClosestGeographicMapCellHistory(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self), p1) }
    fn teleportTo(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::teleportTo(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self), p1) }
    fn setLoad(&mut self, p1: i32) { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::setLoad(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self), p1) }
    fn getSurroundingGeographicMapCellPositionList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getSurroundingGeographicMapCellPositionList(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn isSelected(&mut self) -> bool { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::isSelected(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn shouldAddWaypointFromBuilding(&mut self) -> bool { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::shouldAddWaypointFromBuilding(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn isShowMoreCaptionStates(&mut self) -> bool { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::isShowMoreCaptionStates(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn trackTo(&mut self, p1: String) { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::trackTo(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self), p1) }
    fn trackToDXY(&mut self, p1: i32, p2: i32) { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::trackToDXY(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self), p1, p2) }
    fn buildingChase(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>, p2: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> bool { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::buildingChase(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self), p1, p2) }
    fn getTrackingEvent(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::game::tracking::TrackingEvent::TrackingEvent>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getTrackingEvent(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn allStop(&mut self) { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::allStop(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn isWaypointListEmptyOrOnlyTargets(&mut self) -> bool { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::isWaypointListEmptyOrOnlyTargets(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn getCurrentGeographicMapCellPosition(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getCurrentGeographicMapCellPosition(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn getTopLeftGeographicMapCellPosition(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getTopLeftGeographicMapCellPosition(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn getCaptionAnimationHelper(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::caption::CaptionAnimationHelperBase::CaptionAnimationHelperBaseDyn>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getCaptionAnimationHelper(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn getWaypointBehavior(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::WaypointBehaviorBase::WaypointBehaviorBaseDyn>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getWaypointBehavior(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn getWaypointLogHelper(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::waypoint::WaypointLogHelper::WaypointLogHelperDyn>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getWaypointLogHelper(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn getWaypoint2LogHelper(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::waypoint::Waypoint2LogHelper::Waypoint2LogHelperDyn>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getWaypoint2LogHelper(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
    fn getWaypointRunnableLogHelper(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::waypoint::WaypointRunnableLogHelper::WaypointRunnableLogHelperDyn>>> { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getWaypointRunnableLogHelper(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
}
impl crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHudCompositeInterface::GameNotificationHudCompositeInterface for NullRTSLayer {
    fn getGameNotificationHud(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHudDyn>>> { Self::getGameNotificationHud(self) }
}
impl crate::org::allbinary::game::combat::destroy::event::DestroyedEventListenerInterface::DestroyedEventListenerInterface for NullRTSLayer {
    fn onDestroyed(&mut self, mut destroyedEvent: Option<Rc<RefCell<DestroyedEvent>>>) { Self::onDestroyed(self, destroyedEvent) }
}
impl crate::org::allbinary::game::input::GameInputInterface::GameInputInterface for NullRTSLayer {
    fn processInput(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processInput(self, layerManager) }
    fn initInputProcessors(&mut self) { Self::initInputProcessors(self) }
}
impl crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface for NullRTSLayer {
    fn getSourceId(&mut self) -> i32 { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::getSourceId(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
}
impl crate::org::allbinary::game::input::PlayerGameInputCompositeInterface::PlayerGameInputCompositeInterface for NullRTSLayer {
    fn getPlayerGameInput(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>> { Self::getPlayerGameInput(self) }
}
impl crate::org::allbinary::game::input::BuildMenuCompositeInterface::BuildMenuCompositeInterface for NullRTSLayer {
    fn getCurrentScrollSelectionForm(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>> { Self::getCurrentScrollSelectionForm(self) }
    fn setCurrentScrollSelectionForm(&mut self, mut currentScrollSelectionForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>>) { Self::setCurrentScrollSelectionForm(self, currentScrollSelectionForm) }
    fn getBuildingScrollSelectionForm(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>> { Self::getBuildingScrollSelectionForm(self) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for NullRTSLayer {
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { Self::onEvent(self, eventObject) }
}
impl crate::org::allbinary::game::combat::destroy::DestroyableInterface::DestroyableInterface for NullRTSLayer {
    fn isDestroyed(&mut self) -> bool { crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer::isDestroyed(crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn::as_NullPathFindingLayer_mut(self)) }
}
impl crate::org::allbinary::game::tick::TickableInterface::TickableInterface for NullRTSLayer {
    fn processTick(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processTick(self, allBinaryLayerManager) }
}

impl NullRTSLayer {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: NullPathFindingLayer::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getName(&mut self) -> String {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    // throws Exception
    pub fn processInput(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn initInputProcessors(&mut self) {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn getGameNotificationHud(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHud::GameNotificationHudDyn>>> {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn getCurrentScrollSelectionForm(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>> {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn setCurrentScrollSelectionForm(&mut self, mut currentScrollSelectionForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>>) {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn getBuildingScrollSelectionForm(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>> {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn getPlayerGameInput(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>> {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    // throws Exception
    pub fn onDestroyed(&mut self, mut destroyedEvent: Option<Rc<RefCell<DestroyedEvent>>>) {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    // throws Exception
    pub fn processTick(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn getCapital(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::capital::Capital::CapitalDyn>>> {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn getRTSFormInput(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>>> {
        return NullRTSFormInputFactory::getInstance();
    }
    

    pub fn add(&mut self, mut sound: Option<Rc<RefCell<dyn crate::org::allbinary::media::audio::Sound::SoundDyn>>>) {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn getPlayerOwnedRTSLayers(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::PlayerOwnedRTSLayers::PlayerOwnedRTSLayersDyn>>> {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    pub fn implmentsArtificialIntelligenceCompositeInterface(&mut self) -> bool {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
    

    // throws Exception
    pub fn processInputOnReference(mut sharedReceiver: Option<Rc<RefCell<NullRTSLayer>>>, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn RTSPlayerLayerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn RTSPlayerLayerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::PathFindingLayerInterface::PathFindingLayerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::PathFindingLayerInterface::PathFindingLayerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::identification::GroupInterfaceCompositeInterface::GroupInterfaceCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::identification::GroupInterfaceCompositeInterface::GroupInterfaceCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::waypoint::WaypointLayerInterface::WaypointLayerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::waypoint::WaypointLayerInterface::WaypointLayerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHudCompositeInterface::GameNotificationHudCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::ag::layer::hud::basic::notification::GameNotificationHudCompositeInterface::GameNotificationHudCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::combat::destroy::event::DestroyedEventListenerInterface::DestroyedEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::combat::destroy::event::DestroyedEventListenerInterface::DestroyedEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInputInterface::GameInputInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputInterface::GameInputInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameKeyEventSourceInterface::GameKeyEventSourceInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PlayerGameInputCompositeInterface::PlayerGameInputCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInputCompositeInterface::PlayerGameInputCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::BuildMenuCompositeInterface::BuildMenuCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::BuildMenuCompositeInterface::BuildMenuCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::combat::destroy::DestroyableInterface::DestroyableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::combat::destroy::DestroyableInterface::DestroyableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::tick::TickableInterface::TickableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::tick::TickableInterface::TickableInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSPlayerLayerInterface::RTSPlayerLayerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " NullRTSLayer NullPathFindingLayer ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " NullRTSLayer NullPathFindingLayer ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn>>));
        }
        this
    }
}
impl std::ops::Deref for NullRTSLayer {
    type Target = NullPathFindingLayer;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NullRTSLayer {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayerDyn for NullRTSLayer {
    fn as_NullPathFindingLayer(&self) -> &crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer { &self.base }
    fn as_NullPathFindingLayer_mut(&mut self) -> &mut crate::org::allbinary::game::layer::NullPathFindingLayer::NullPathFindingLayer { &mut self.base }
    fn getName(&mut self) -> String { Self::getName(self) }
}


