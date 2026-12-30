// 
// AllBinary Open License Version 1 
// Copyright (c) 2003 AllBinary 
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
// package org.allbinary.game.input.form
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInput;
use crate::org::allbinary::game::layer::DemoLockedWithCostLayerInterfaceFactoryInterface::DemoLockedWithCostLayerInterfaceFactoryInterface;
use crate::org::allbinary::game::layer::GeographicMapCellPositionAreaBase::GeographicMapCellPositionAreaBase;
use crate::org::allbinary::game::layer::RTSGameStrings::RTSGameStrings;
use crate::org::allbinary::game::layer::RTSLayer::RTSLayer;
use crate::org::allbinary::game::layer::RTSPlayerLayerInterface::RTSPlayerLayerInterface;
use crate::org::allbinary::game::layer::capital::Capital::Capital;
use crate::org::allbinary::game::layer::item::LayerInterfaceFactoryImageItem::LayerInterfaceFactoryImageItem;
use crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem;
use crate::org::allbinary::media::audio::BuildingSound::BuildingSound;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::java::bool::BooleanFactory::BooleanFactory;
use crate::org::allbinary::logic::system::security::licensing::LockedFeatureNotificationUtil::LockedFeatureNotificationUtil;
use crate::org::allbinary::logic::system::security::licensing::LockedUtil::LockedUtil;
use crate::org::allbinary::game::identification::Group::Group;
use crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManager;
use crate::org::allbinary::game::layer::hud::event::GameNotificationEvent::GameNotificationEvent;
use crate::org::allbinary::game::layer::hud::event::GameNotificationEventHandler::GameNotificationEventHandler;
use crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayer;
use crate::org::allbinary::graphics::GPoint::GPoint;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::media::audio::ErrorSound::ErrorSound;
use crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPosition;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellType;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCompositeInterface::GeographicMapCompositeInterface;
use crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMapCellPositionFactory::SimpleGeographicMapCellPositionFactory;
use crate::org::allbinary::media::graphics::geography::map::drop::DropCellPositionHistory::DropCellPositionHistory;
use crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMapCellTypeFactory::RaceTrackGeographicMapCellTypeFactory;
use crate::java::lang::Exception::*;
use crate::java::lang::RuntimeException::*;
use super::RTSFormInput::RTSFormInput;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BuildingRTSFormInput {
    pub base: RTSFormInput,
    pub isUnitProducer: bool,
    pub buildOnPathGameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
    pub spotTakenGameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
    pub selectBuildSpotGameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
    pub roadCollisionGameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
    pub noMoneyGameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
    pub buildingCollisionGameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
    pub structureToCloseCollisionGameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
    pub buildingGameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
    pub mapEdgeGameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
    pub dropCellPositionHistory: Option<Rc<RefCell<DropCellPositionHistory>>>,
}


impl BuildingRTSFormInput {
    

    pub fn new_struct(mut groupInterface: Vec<Option<Rc<RefCell<Group>>>>, mut isUnitProducer: bool) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(groupInterface, isUnitProducer);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut groupInterface: Vec<Option<Rc<RefCell<Group>>>>, mut isUnitProducer: bool) {
        let this: &mut Self = self;
    this.base = RTSFormInput::new_struct(groupInterface.clone());
        this.dropCellPositionHistory = DropCellPositionHistory::getInstance();
        // super(...) is in the struct literal above
        this.isUnitProducer = isUnitProducer.clone();
        let mut smallIntegerSingletonFactory: Option<Rc<RefCell<SmallIntegerSingletonFactory>>> = SmallIntegerSingletonFactory::getInstance();
        let mut basicColorFactory: Option<Rc<RefCell<BasicColorFactory>>> = BasicColorFactory::getInstance();
        this.buildOnPathGameNotificationEvent = { let java_value = (GameNotificationEvent::new(crate::java::lang::JavaSelf::java_box_reference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))), { let java_argument = ({ let java_field = jcall!(RTSGameStrings::getInstance()).BUILD_ON_PATH.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(2); java_argument }, ({ let java_field = jcall!(basicColorFactory).PINK.clone(); java_field }).clone(), { let java_argument = ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone(); java_argument })).clone(); java_value };
        this.spotTakenGameNotificationEvent = { let java_value = (GameNotificationEvent::new(crate::java::lang::JavaSelf::java_box_reference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))), { let java_argument = ({ let java_field = jcall!(RTSGameStrings::getInstance()).SPOT_TAKEN.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(2); java_argument }, ({ let java_field = jcall!(basicColorFactory).PINK.clone(); java_field }).clone(), { let java_argument = ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone(); java_argument })).clone(); java_value };
        this.selectBuildSpotGameNotificationEvent = { let java_value = (GameNotificationEvent::new(crate::java::lang::JavaSelf::java_box_reference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))), { let java_argument = ({ let java_field = jcall!(RTSGameStrings::getInstance()).SELECT_BUILD_SPOT.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(2); java_argument }, ({ let java_field = jcall!(basicColorFactory).PINK.clone(); java_field }).clone(), { let java_argument = ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone(); java_argument })).clone(); java_value };
        this.roadCollisionGameNotificationEvent = { let java_value = (GameNotificationEvent::new(crate::java::lang::JavaSelf::java_box_reference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))), { let java_argument = ({ let java_field = jcall!(RTSGameStrings::getInstance()).ROAD_COLLISION.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(2); java_argument }, ({ let java_field = jcall!(basicColorFactory).PINK.clone(); java_field }).clone(), { let java_argument = ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone(); java_argument })).clone(); java_value };
        this.noMoneyGameNotificationEvent = { let java_value = (GameNotificationEvent::new(crate::java::lang::JavaSelf::java_box_reference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))), { let java_argument = ({ let java_field = jcall!(RTSGameStrings::getInstance()).NO_MONEY.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(2); java_argument }, ({ let java_field = jcall!(basicColorFactory).PINK.clone(); java_field }).clone(), { let java_argument = ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone(); java_argument })).clone(); java_value };
        this.buildingCollisionGameNotificationEvent = { let java_value = (GameNotificationEvent::new(crate::java::lang::JavaSelf::java_box_reference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))), { let java_argument = ({ let java_field = jcall!(RTSGameStrings::getInstance()).BUILDING_COLLISION.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(2); java_argument }, ({ let java_field = jcall!(basicColorFactory).PINK.clone(); java_field }).clone(), { let java_argument = ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone(); java_argument })).clone(); java_value };
        this.structureToCloseCollisionGameNotificationEvent = { let java_value = (GameNotificationEvent::new(crate::java::lang::JavaSelf::java_box_reference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))), { let java_argument = ({ let java_field = jcall!(RTSGameStrings::getInstance()).STRUCTURE_TO_CLOSE.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(2); java_argument }, ({ let java_field = jcall!(basicColorFactory).PINK.clone(); java_field }).clone(), { let java_argument = ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone(); java_argument })).clone(); java_value };
        this.buildingGameNotificationEvent = { let java_value = (GameNotificationEvent::new(crate::java::lang::JavaSelf::java_box_reference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))), { let java_argument = ({ let java_field = jcall!(RTSGameStrings::getInstance()).BUILDING.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(2); java_argument }, ({ let java_field = jcall!(basicColorFactory).PINK.clone(); java_field }).clone(), { let java_argument = ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone(); java_argument })).clone(); java_value };
        this.mapEdgeGameNotificationEvent = { let java_value = (GameNotificationEvent::new(crate::java::lang::JavaSelf::java_box_reference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))), { let java_argument = ({ let java_field = jcall!(RTSGameStrings::getInstance()).MAP_EDGE.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(2); java_argument }, ({ let java_field = jcall!(basicColorFactory).PINK.clone(); java_field }).clone(), { let java_argument = ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone(); java_argument })).clone(); java_value };
    }

    pub fn new(mut groupInterface: Vec<Option<Rc<RefCell<Group>>>>, mut isUnitProducer: bool) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(groupInterface, isUnitProducer);
        this
    }
    

    // throws Exception
    pub fn setAllBinaryGameLayerManager(&mut self, mut allBinaryGameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>) {
        { let java_arguments = (allBinaryGameLayerManager.clone(),); self.base.setAllBinaryGameLayerManager(java_arguments.0) };
        let mut geographicMapCompositeInterface: Option<Rc<RefCell<dyn GeographicMapCompositeInterface>>> = { let reference = (allBinaryGameLayerManager).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn GeographicMapCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        let mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>> = jcall!(geographicMapCompositeInterface).getGeographicMapInterface()[(0) as usize].clone();
        { let java_receiver = self.buildOnPathGameNotificationEvent.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getForegroundBasicColor(jcall!(geographicMapInterface)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0); };
        { let java_receiver = self.spotTakenGameNotificationEvent.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getForegroundBasicColor(jcall!(geographicMapInterface)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0); };
        { let java_receiver = self.selectBuildSpotGameNotificationEvent.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getForegroundBasicColor(jcall!(geographicMapInterface)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0); };
        { let java_receiver = self.roadCollisionGameNotificationEvent.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getForegroundBasicColor(jcall!(geographicMapInterface)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0); };
        { let java_receiver = self.noMoneyGameNotificationEvent.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getForegroundBasicColor(jcall!(geographicMapInterface)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0); };
        { let java_receiver = self.buildingCollisionGameNotificationEvent.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getForegroundBasicColor(jcall!(geographicMapInterface)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0); };
        { let java_receiver = self.structureToCloseCollisionGameNotificationEvent.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getForegroundBasicColor(jcall!(geographicMapInterface)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0); };
        { let java_receiver = self.buildingGameNotificationEvent.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getForegroundBasicColor(jcall!(geographicMapInterface)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0); };
        { let java_receiver = self.mapEdgeGameNotificationEvent.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getForegroundBasicColor(jcall!(geographicMapInterface)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0); };
    }
    

    // throws Exception
    pub fn processGameSpecific(&mut self, mut associatedRtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>>, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut itemIndex: i32) {
        { let java_arguments = (layerManager.clone(),); self.base.process(java_arguments.0) };
        { let java_arguments = (rtsPlayerLayerInterface.clone(), layerManager.clone(), item.clone(), itemIndex.clone(),); crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn::buildFromMotionInput(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3) };
    }
    

    pub fn isPositionBlocked(&mut self) -> bool {
        return { let java_receiver = self.dropCellPositionHistory.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn::getSelectedGeographicCellPosition(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }.map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>); java_argument },); let java_result = jcall!(java_receiver).isCellPositionWithDrop(java_arguments.0); java_result };
    }
    

    pub fn isDemoLocked(&mut self, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>) -> bool {
        let mut factoryItem: Option<Rc<RefCell<LayerInterfaceFactoryImageItem>>> = (item).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<LayerInterfaceFactoryImageItem>() }, "ClassCastException: not a LayerInterfaceFactoryImageItem"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<LayerInterfaceFactoryImageItem>) } });
        let mut layerInterfaceFactoryInterface: Option<Rc<RefCell<dyn DemoLockedWithCostLayerInterfaceFactoryInterface>>> = { let source = (jcall!(factoryItem).getLayerInterfaceFactoryInterface()).clone(); source.as_ref().map(|reference| crate::java::lang::JavaSelf::java_interface_cast::<dyn DemoLockedWithCostLayerInterfaceFactoryInterface, _>(&source).expect("ClassCastException: incompatible Java interface")) };
        if ({ let java_value = jcall!(LockedUtil::getInstance()).isLocked(); java_value }) && jcall!(layerInterfaceFactoryInterface).isDemoLocked() {
            return true;
        } else {
            return false;
        }
    }
    

    // throws Exception
    pub fn buildFromMotionInput(&mut self, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut itemIndex: i32) {
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        jcall!(self.logUtil).putF(({ let java_field = jcall!(commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("buildFromMotionInput"));
        if crate::java::lang::JavaSelf::java_is_null(&(layerManager)) {
            panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
        }
        let mut geographicMapCompositeInterface: Option<Rc<RefCell<dyn GeographicMapCompositeInterface>>> = { let reference = (layerManager).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn GeographicMapCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        let mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>> = jcall!(geographicMapCompositeInterface).getGeographicMapInterface()[(0) as usize].clone();
        if { let java_arguments = (item.clone(),); crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn::isDemoLocked(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) } {
            { let java_receiver = rtsPlayerLayerInterface.clone(); let java_arguments = ({ let java_argument = ErrorSound::getInstance(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
            jcall!(LockedFeatureNotificationUtil::getInstance()).fireWithColor({ let java_argument = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getForegroundBasicColor(jcall!(geographicMapInterface)) }; java_argument });
            return;
        }
        let mut geographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> = { let java_arguments = (); crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn::getSelectedGeographicCellPosition(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        if !match (&geographicMapCellPosition, &crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMapCellPositionFactory::SimpleGeographicMapCellPositionFactory_NULL_GEOGRAPHIC_MAP_CELL_POSITION.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            if !{ let java_arguments = (); crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn::isPositionBlocked(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
                let mut geographicMapCellType: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>> = { let java_arguments = (geographicMapCellPosition.clone(),); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getCellTypeAt(jcall!(geographicMapInterface), java_arguments.0) };
                let mut raceTrackGeographicMapCellTypeFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMapCellTypeFactory::RaceTrackGeographicMapCellTypeFactoryDyn>>> = (jcall!(geographicMapInterface).getGeographicMapCellTypeFactory()).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMapCellTypeFactory::RaceTrackGeographicMapCellTypeFactoryDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
                if !jcall!(raceTrackGeographicMapCellTypeFactory).isPath(geographicMapCellType.clone()) {
                    if match (&self.newUnconstructedRTSLayerInterfaceArray[(itemIndex) as usize], &CollidableDestroyableDamageableLayer::getNullInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                        { let java_index = (itemIndex) as usize; self.newUnconstructedRTSLayerInterfaceArray[java_index] = { let java_arguments = (layerManager.clone(), item.clone(), geographicMapCellPosition.clone(),); crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn::getInstance(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) }; };
                    } else {
                        let mut positionedLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>> = (self.newUnconstructedRTSLayerInterfaceArray[(itemIndex) as usize]).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
                        let mut cellPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = jcall!(geographicMapCellPosition).getPoint();
                        { let java_arguments = ({ let java_argument = jcall!(cellPoint).getX(); java_argument }, { let java_argument = jcall!(cellPoint).getY(); java_argument }, { let java_argument = jcall!(cellPoint).getZ(); java_argument },); crate::org::allbinary::layer::Layer::LayerDyn::setPosition(jcall!(positionedLayer), java_arguments.0, java_arguments.1, java_arguments.2) };
                        { let java_arguments = (geographicMapInterface.clone(),); crate::org::allbinary::game::layer::GeographicMapCellPositionAreaInterface::GeographicMapCellPositionAreaInterface::update(jcall!(({ let java_field = jcall!(positionedLayer).as_RTSLayer_mut().geographicMapCellPositionAreaBase.clone(); java_field })), java_arguments.0) };
                    }
                    let mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>> = (self.newUnconstructedRTSLayerInterfaceArray[(itemIndex) as usize]).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
                    { let java_arguments = (rtsPlayerLayerInterface.clone(), layerManager.clone(), rtsLayer.clone(), itemIndex.clone(),); crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn::attemptBuild(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3) };
                } else {
                    { let java_receiver = rtsPlayerLayerInterface.clone(); let java_arguments = ({ let java_argument = ErrorSound::getInstance(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
                    if !jcall!(rtsPlayerLayerInterface).implmentsArtificialIntelligenceCompositeInterface() {
                        { let java_arguments = (self.buildOnPathGameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(GameNotificationEventHandler::getInstance()), java_arguments.0) };
                    }
                }
            } else {
                { let java_receiver = rtsPlayerLayerInterface.clone(); let java_arguments = ({ let java_argument = ErrorSound::getInstance(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
                if !jcall!(rtsPlayerLayerInterface).implmentsArtificialIntelligenceCompositeInterface() {
                    { let java_arguments = (self.spotTakenGameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(GameNotificationEventHandler::getInstance()), java_arguments.0) };
                }
            }
        } else {
            { let java_receiver = rtsPlayerLayerInterface.clone(); let java_arguments = ({ let java_argument = ErrorSound::getInstance(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
            if !jcall!(rtsPlayerLayerInterface).implmentsArtificialIntelligenceCompositeInterface() {
                { let java_arguments = (self.selectBuildSpotGameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(GameNotificationEventHandler::getInstance()), java_arguments.0) };
            }
        }
    }
    

    // throws Exception
    pub fn attemptBuild(&mut self, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>, mut itemIndex: i32) -> bool {
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("Layer: ")).append({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java::lang::JavaSelf::java_box_reference(layerInterface.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("attemptBuild"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        let mut geographicMapCellPositionArea: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::GeographicMapCellPositionAreaBase::GeographicMapCellPositionAreaBaseDyn>>> = ({ let java_field = jcall!(layerInterface).as_RTSLayer_mut().geographicMapCellPositionAreaBase.clone(); java_field }).clone();
        let mut occupyList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = { let java_arguments = (); crate::org::allbinary::game::layer::GeographicMapCellPositionAreaInterface::GeographicMapCellPositionAreaInterface::getOccupyingGeographicMapCellPositionList(jcall!(geographicMapCellPositionArea)) };
        if !{ let java_arguments = (rtsPlayerLayerInterface.clone(), layerInterface.clone(),); crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn::isBuildAttemptValid(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) } {
            return false;
        }
        let mut geographicMapCellType: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>> = None;
        for index in (0..={ let java_bound = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(occupyList)) } - 1; java_bound }).rev() {
            let mut geographicMapCompositeInterface: Option<Rc<RefCell<dyn GeographicMapCompositeInterface>>> = { let reference = (layerManager).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn GeographicMapCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
            let mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>> = jcall!(geographicMapCompositeInterface).getGeographicMapInterface()[(0) as usize].clone();
            geographicMapCellType = { let java_value = ({ let java_arguments = ({ let erased = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(occupyList), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPosition>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>) }) },); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getCellTypeAt(jcall!(geographicMapInterface), java_arguments.0) }).clone(); java_value };
            let mut raceTrackGeographicMapCellTypeFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMapCellTypeFactory::RaceTrackGeographicMapCellTypeFactoryDyn>>> = (jcall!(geographicMapInterface).getGeographicMapCellTypeFactory()).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMapCellTypeFactory::RaceTrackGeographicMapCellTypeFactoryDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
            if jcall!(raceTrackGeographicMapCellTypeFactory).isPath(geographicMapCellType.clone()) {
                { let java_receiver = rtsPlayerLayerInterface.clone(); let java_arguments = ({ let java_argument = ErrorSound::getInstance(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
                if !jcall!(rtsPlayerLayerInterface).implmentsArtificialIntelligenceCompositeInterface() {
                    { let java_arguments = (self.roadCollisionGameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(GameNotificationEventHandler::getInstance()), java_arguments.0) };
                }
                return false;
            }
        }
        let mut cost: i32 = { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::getCost(jcall!(layerInterface)) };
        let mut capital: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::capital::Capital::CapitalDyn>>> = jcall!(rtsPlayerLayerInterface).getCapital();
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(String::from("Trying to Build: "));
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::getName(jcall!(layerInterface)) }; java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        jcall!(stringBuffer).append(String::from(" for: $"));
        jcall!(stringBuffer).appendint(cost.clone());
        jcall!(stringBuffer).append(String::from(" with "));
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(capital).getTotalMoney(); java_argument },); jcall!(java_receiver).appendint(java_arguments.0); };
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("attemptBuild"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        if cost <= jcall!(capital).getTotalMoney() {
            jcall!(layerInterface).construct(rtsPlayerLayerInterface.clone());
            { let java_index = (itemIndex) as usize; self.newUnconstructedRTSLayerInterfaceArray[java_index] = CollidableDestroyableDamageableLayer::getNullInstance(); };
            jcall!(capital).removeMoney(cost.clone());
            { let java_arguments = (rtsPlayerLayerInterface.clone(), layerManager.clone(), layerInterface.clone(),); crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn::add(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1, java_arguments.2) };
            return true;
        } else {
            { let java_receiver = rtsPlayerLayerInterface.clone(); let java_arguments = ({ let java_argument = ErrorSound::getInstance(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
            if !jcall!(rtsPlayerLayerInterface).implmentsArtificialIntelligenceCompositeInterface() {
                { let java_arguments = (self.noMoneyGameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(GameNotificationEventHandler::getInstance()), java_arguments.0) };
            }
            return false;
        }
    }
    

    // throws Exception
    pub fn isBuildAttemptValid(&mut self, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) -> bool {
        let mut geographicMapCellPositionArea: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::GeographicMapCellPositionAreaBase::GeographicMapCellPositionAreaBaseDyn>>> = ({ let java_field = jcall!(layerInterface).as_RTSLayer_mut().geographicMapCellPositionAreaBase.clone(); java_field }).clone();
        let mut occupyList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = { let java_arguments = (); crate::org::allbinary::game::layer::GeographicMapCellPositionAreaInterface::GeographicMapCellPositionAreaInterface::getOccupyingGeographicMapCellPositionList(jcall!(geographicMapCellPositionArea)) };
        if jcall!(self.dropCellPositionHistory).anyCellPositionWithDrop(occupyList.clone()) {
            { let java_receiver = rtsPlayerLayerInterface.clone(); let java_arguments = ({ let java_argument = ErrorSound::getInstance(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
            if !jcall!(rtsPlayerLayerInterface).implmentsArtificialIntelligenceCompositeInterface() {
                { let java_arguments = (self.buildingCollisionGameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(GameNotificationEventHandler::getInstance()), java_arguments.0) };
            }
            return false;
        }
        if self.isUnitProducer && { let java_receiver = self.dropCellPositionHistory.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::GeographicMapCellPositionAreaInterface::GeographicMapCellPositionAreaInterface::getSurroundingGeographicMapCellPositionList(jcall!(geographicMapCellPositionArea)) }; java_argument },); let java_result = jcall!(java_receiver).anyCellPositionWithDrop(java_arguments.0); java_result } {
            { let java_receiver = rtsPlayerLayerInterface.clone(); let java_arguments = ({ let java_argument = ErrorSound::getInstance(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
            if !jcall!(rtsPlayerLayerInterface).implmentsArtificialIntelligenceCompositeInterface() {
                { let java_arguments = (self.structureToCloseCollisionGameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(GameNotificationEventHandler::getInstance()), java_arguments.0) };
            }
            return false;
        } else {
            if { let java_arguments = (layerInterface.clone(),); crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn::isSurroundingCellsOffMap(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) } {
                { let java_receiver = rtsPlayerLayerInterface.clone(); let java_arguments = ({ let java_argument = ErrorSound::getInstance(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
                if !jcall!(rtsPlayerLayerInterface).implmentsArtificialIntelligenceCompositeInterface() {
                    { let java_arguments = (self.mapEdgeGameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(GameNotificationEventHandler::getInstance()), java_arguments.0) };
                }
                return false;
            }
        }
        return true;
    }
    

    // throws Exception
    pub fn add(&mut self, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) {
        let mut geographicMapCellPositionArea: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::GeographicMapCellPositionAreaBase::GeographicMapCellPositionAreaBaseDyn>>> = ({ let java_field = jcall!(layerInterface).as_RTSLayer_mut().geographicMapCellPositionAreaBase.clone(); java_field }).clone();
        let mut occupyList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = { let java_arguments = (); crate::org::allbinary::game::layer::GeographicMapCellPositionAreaInterface::GeographicMapCellPositionAreaInterface::getOccupyingGeographicMapCellPositionList(jcall!(geographicMapCellPositionArea)) };
        jcall!(self.dropCellPositionHistory).addAll(occupyList.clone(), layerInterface.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>));
        let mut rtsPlayerGameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>>> = (jcall!(rtsPlayerLayerInterface).getPlayerGameInput()).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
        { let java_receiver = rtsPlayerGameInput.clone(); let java_arguments = (layerInterface.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn::getSelectedGeographicCellPosition(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).setSelectedRTSLayer(java_arguments.0, java_arguments.1); };
        { let java_arguments = (layerInterface.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>),); crate::org::allbinary::layer::LayerManager::LayerManagerDyn::append(jcall!(layerManager), java_arguments.0) };
        { let java_receiver = rtsPlayerLayerInterface.clone(); let java_arguments = ({ let java_argument = BuildingSound::getInstance(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
        if !jcall!(rtsPlayerLayerInterface).implmentsArtificialIntelligenceCompositeInterface() {
            { let java_arguments = (self.buildingGameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(GameNotificationEventHandler::getInstance()), java_arguments.0) };
        }
    }
    

    pub fn isSurroundingCellsOffMap(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) -> bool {
        let mut geographicMapCellPositionArea: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::GeographicMapCellPositionAreaBase::GeographicMapCellPositionAreaBaseDyn>>> = ({ let java_field = jcall!(layerInterface).as_RTSLayer_mut().geographicMapCellPositionAreaBase.clone(); java_field }).clone();
        let mut occupyList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = { let java_arguments = (); crate::org::allbinary::game::layer::GeographicMapCellPositionAreaInterface::GeographicMapCellPositionAreaInterface::getOccupyingGeographicMapCellPositionList(jcall!(geographicMapCellPositionArea)) };
        let mut surroundList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = { let java_arguments = (); crate::org::allbinary::game::layer::GeographicMapCellPositionAreaInterface::GeographicMapCellPositionAreaInterface::getSurroundingGeographicMapCellPositionList(jcall!(geographicMapCellPositionArea)) };
        let mut occupySize: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(occupyList)) };
        let mut surroundSize: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(surroundList)) };
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(String::from("occupySize: "));
        jcall!(stringBuffer).appendint(occupySize.clone());
        jcall!(stringBuffer).append(String::from(" surroundSize: "));
        jcall!(stringBuffer).appendint(surroundSize.clone());
        jcall!(stringBuffer).append(String::from(" surroundList: "));
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java::lang::JavaSelf::java_box_reference(surroundList.clone())); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("isSurroundingCellsOffMap"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        let mut isSurroundOffMap: bool = false;
        if occupySize == 1 && surroundSize != 8 {
            isSurroundOffMap = true;
        } else if occupySize == 4 && surroundSize != 12 {
            isSurroundOffMap = true;
        }
        if occupySize == 0 || isSurroundOffMap {
            return true;
        } else {
            return false;
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BuildingRTSFormInput RTSFormInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::form::BuildingRTSFormInput::BuildingRTSFormInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " BuildingRTSFormInput RTSFormInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: RTSFormInput::default_struct(),
            isUnitProducer: false,
            buildOnPathGameNotificationEvent: None,
            spotTakenGameNotificationEvent: None,
            selectBuildSpotGameNotificationEvent: None,
            roadCollisionGameNotificationEvent: None,
            noMoneyGameNotificationEvent: None,
            buildingCollisionGameNotificationEvent: None,
            structureToCloseCollisionGameNotificationEvent: None,
            buildingGameNotificationEvent: None,
            mapEdgeGameNotificationEvent: None,
            dropCellPositionHistory: None,
        }
    }
}
impl std::ops::Deref for BuildingRTSFormInput {
    type Target = RTSFormInput;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BuildingRTSFormInput {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait BuildingRTSFormInputDyn: crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn {
    fn as_BuildingRTSFormInput(&self) -> &BuildingRTSFormInput;
    fn as_BuildingRTSFormInput_mut(&mut self) -> &mut BuildingRTSFormInput;
    fn isPositionBlocked(&mut self) -> bool { BuildingRTSFormInput::isPositionBlocked(self.as_BuildingRTSFormInput_mut()) }
    fn isDemoLocked(&mut self, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>) -> bool { BuildingRTSFormInput::isDemoLocked(self.as_BuildingRTSFormInput_mut(), item) }
    fn buildFromMotionInput(&mut self, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut itemIndex: i32) { BuildingRTSFormInput::buildFromMotionInput(self.as_BuildingRTSFormInput_mut(), rtsPlayerLayerInterface, layerManager, item, itemIndex) }
    fn attemptBuild(&mut self, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>, mut itemIndex: i32) -> bool { BuildingRTSFormInput::attemptBuild(self.as_BuildingRTSFormInput_mut(), rtsPlayerLayerInterface, layerManager, layerInterface, itemIndex) }
    fn isBuildAttemptValid(&mut self, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) -> bool { BuildingRTSFormInput::isBuildAttemptValid(self.as_BuildingRTSFormInput_mut(), rtsPlayerLayerInterface, layerInterface) }
    fn add(&mut self, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) { BuildingRTSFormInput::add(self.as_BuildingRTSFormInput_mut(), rtsPlayerLayerInterface, layerManager, layerInterface) }
    fn isSurroundingCellsOffMap(&mut self, mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) -> bool { BuildingRTSFormInput::isSurroundingCellsOffMap(self.as_BuildingRTSFormInput_mut(), layerInterface) }
}
impl BuildingRTSFormInputDyn for BuildingRTSFormInput {
    fn as_BuildingRTSFormInput(&self) -> &BuildingRTSFormInput { self }
    fn as_BuildingRTSFormInput_mut(&mut self) -> &mut BuildingRTSFormInput { self }
}

impl crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn for BuildingRTSFormInput {
    fn as_RTSFormInput(&self) -> &crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInput { &self.base }
    fn as_RTSFormInput_mut(&mut self) -> &mut crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInput { &mut self.base }
    fn setAllBinaryGameLayerManager(&mut self, mut allBinaryGameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>) { Self::setAllBinaryGameLayerManager(self, allBinaryGameLayerManager) }
    fn processGameSpecific(&mut self, mut associatedRtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>>, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut itemIndex: i32) { Self::processGameSpecific(self, associatedRtsLayer, rtsPlayerLayerInterface, layerManager, item, itemIndex) }
}


