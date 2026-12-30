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
// package org.allbinary.game.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Canvas::Canvas;
use crate::org::allbinary::game::layer::RTSGameStrings::RTSGameStrings;
use crate::org::allbinary::game::layer::RTSLayer::RTSLayer;
use crate::org::allbinary::game::layer::RTSLayerInfoPaintable::RTSLayerInfoPaintable;
use crate::org::allbinary::game::layer::RTSPlayerLayerInterface::RTSPlayerLayerInterface;
use crate::org::allbinary::game::layer::capital::Capital::Capital;
use crate::org::allbinary::media::audio::DowngradeSound::DowngradeSound;
use crate::org::allbinary::media::audio::UpgradeSound::UpgradeSound;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::org::allbinary::util::BasicArrayListUtil::BasicArrayListUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::java::bool::BooleanFactory::BooleanFactory;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::InputFeatureFactory::InputFeatureFactory;
use crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent;
use crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManager;
use crate::org::allbinary::game::layer::hud::event::GameNotificationEvent::GameNotificationEvent;
use crate::org::allbinary::game::layer::hud::event::GameNotificationEventHandler::GameNotificationEventHandler;
use crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayer;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::logic::util::visitor::Visitor::Visitor;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::media::audio::ErrorSound::ErrorSound;
use crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCompositeInterface::GeographicMapCompositeInterface;
use crate::java::lang::Exception::*;
use super::PlayerGameInput::PlayerGameInput;
use super::GameInputProcessor::GameInputProcessor;
use super::SelectRTSLayerVisitorFactoryInterface::SelectRTSLayerVisitorFactoryInterface;
use super::RTSPlayerGameInput::RTSPlayerGameInput;
use super::SelectedRTSLayersPlayerUpgradeGameInputProcessor::SelectedRTSLayersPlayerUpgradeGameInputProcessor;
use super::SelectedRTSLayersPlayerDowngradeGameInputProcessor::SelectedRTSLayersPlayerDowngradeGameInputProcessor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct SelectedRTSLayersPlayerGameInput {
    pub base: PlayerGameInput,
    pub inputProcessorArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>>>,
    pub list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub isSingleKeyProcessing: bool,
    pub selectedRTSLayersList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub preSelectedRTSLayersList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub paintSelectedRTSLayersList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>,
    pub selectRTSLayerVisitorInterface: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::visitor::Visitor::VisitorDyn>>>,
    pub upgradeGameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
    pub noMoneyGameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
    pub downgradeGameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
}

impl crate::org::allbinary::game::input::event::DownGameKeyEventListenerInterface::DownGameKeyEventListenerInterface for SelectedRTSLayersPlayerGameInput {
    fn onDownGameKeyEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onDownGameKeyEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}
impl crate::org::allbinary::game::input::event::GameKeyEventListenerInterface::GameKeyEventListenerInterface for SelectedRTSLayersPlayerGameInput {
}
impl crate::org::allbinary::game::input::event::PressGameKeyEventListenerInterface::PressGameKeyEventListenerInterface for SelectedRTSLayersPlayerGameInput {
    fn onPressGameKeyEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onPressGameKeyEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}
impl crate::org::allbinary::game::input::event::UpGameKeyEventListenerInterface::UpGameKeyEventListenerInterface for SelectedRTSLayersPlayerGameInput {
    fn onUpGameKeyEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onUpGameKeyEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for SelectedRTSLayersPlayerGameInput {
    fn onEvent(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}

impl SelectedRTSLayersPlayerGameInput {
    

    pub fn new_struct(mut towerInfoPaintable: Option<Rc<RefCell<RTSLayerInfoPaintable>>>, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut playerInputId: i32, mut selectRTSLayerVisitorFactoryInterface: Option<Rc<RefCell<dyn SelectRTSLayerVisitorFactoryInterface>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(towerInfoPaintable, rtsPlayerLayerInterface, list, playerInputId, selectRTSLayerVisitorFactoryInterface);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut towerInfoPaintable: Option<Rc<RefCell<RTSLayerInfoPaintable>>>, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut playerInputId: i32, mut selectRTSLayerVisitorFactoryInterface: Option<Rc<RefCell<dyn SelectRTSLayerVisitorFactoryInterface>>>) {
        let this: &mut Self = self;
    this.base = PlayerGameInput::new_struct(list.clone(), BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayListD::BasicArrayListDDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>), playerInputId.clone());
        this.inputProcessorArray = vec![None; (({ let java_field = jcall!(InputFactory::InputFactory::getInstance()).MAX.clone(); java_field })) as usize];
        this.isSingleKeyProcessing = ({ let java_value = jcall!(Features::getInstance()).isFeature(({ let java_field = jcall!(InputFeatureFactory::getInstance()).SINGLE_KEY_REPEAT_PRESS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)); java_value }) || jcall!(Features::getInstance()).isFeature(({ let java_field = jcall!(InputFeatureFactory::getInstance()).SINGLE_KEY_PRESS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>));
        this.selectedRTSLayersList = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this.preSelectedRTSLayersList = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this.paintSelectedRTSLayersList = jcall!(BasicArrayListUtil::getInstance()).getImmutableInstance();
        // super(...) is in the struct literal above
        this.initInputProcessors();
        this.rtsPlayerLayerInterface = rtsPlayerLayerInterface.clone();
        this.list = list.clone();
        this.selectRTSLayerVisitorInterface = { let java_value = (jcall!(selectRTSLayerVisitorFactoryInterface).create(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::input::SelectedRTSLayersPlayerGameInput::SelectedRTSLayersPlayerGameInput>(crate::java::lang::JavaSelf::java_self_address(&*this)))).clone(); java_value };
        let mut smallIntegerSingletonFactory: Option<Rc<RefCell<SmallIntegerSingletonFactory>>> = SmallIntegerSingletonFactory::getInstance();
        let mut basicColorFactory: Option<Rc<RefCell<BasicColorFactory>>> = BasicColorFactory::getInstance();
        this.upgradeGameNotificationEvent = { let java_value = (GameNotificationEvent::new(crate::java::lang::JavaSelf::java_box_reference(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::input::SelectedRTSLayersPlayerGameInput::SelectedRTSLayersPlayerGameInput>(crate::java::lang::JavaSelf::java_self_address(&*this))), { let java_argument = ({ let java_field = jcall!(RTSGameStrings::getInstance()).UPGRADE.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(2); java_argument }, ({ let java_field = jcall!(basicColorFactory).PINK.clone(); java_field }).clone(), { let java_argument = ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone(); java_argument })).clone(); java_value };
        this.noMoneyGameNotificationEvent = { let java_value = (GameNotificationEvent::new(crate::java::lang::JavaSelf::java_box_reference(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::input::SelectedRTSLayersPlayerGameInput::SelectedRTSLayersPlayerGameInput>(crate::java::lang::JavaSelf::java_self_address(&*this))), { let java_argument = ({ let java_field = jcall!(RTSGameStrings::getInstance()).NO_MONEY.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(2); java_argument }, ({ let java_field = jcall!(basicColorFactory).PINK.clone(); java_field }).clone(), { let java_argument = ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone(); java_argument })).clone(); java_value };
        this.downgradeGameNotificationEvent = { let java_value = (GameNotificationEvent::new(crate::java::lang::JavaSelf::java_box_reference(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::input::SelectedRTSLayersPlayerGameInput::SelectedRTSLayersPlayerGameInput>(crate::java::lang::JavaSelf::java_self_address(&*this))), { let java_argument = ({ let java_field = jcall!(RTSGameStrings::getInstance()).DOWNGRADE.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(smallIntegerSingletonFactory).getAt(2); java_argument }, ({ let java_field = jcall!(basicColorFactory).PINK.clone(); java_field }).clone(), { let java_argument = ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone(); java_argument })).clone(); java_value };
    }

    pub fn new(mut towerInfoPaintable: Option<Rc<RefCell<RTSLayerInfoPaintable>>>, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut playerInputId: i32, mut selectRTSLayerVisitorFactoryInterface: Option<Rc<RefCell<dyn SelectRTSLayerVisitorFactoryInterface>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(towerInfoPaintable, rtsPlayerLayerInterface, list, playerInputId, selectRTSLayerVisitorFactoryInterface);
        this
    }
    

    // throws Exception
    pub fn setAllBinaryGameLayerManager(&mut self, mut allBinaryGameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>) {
        let mut geographicMapCompositeInterface: Option<Rc<RefCell<dyn GeographicMapCompositeInterface>>> = { let reference = (allBinaryGameLayerManager).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn GeographicMapCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        let mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>> = jcall!(geographicMapCompositeInterface).getGeographicMapInterface()[(0) as usize].clone();
        { let java_receiver = self.upgradeGameNotificationEvent.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getForegroundBasicColor(jcall!(geographicMapInterface)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0); };
        { let java_receiver = self.noMoneyGameNotificationEvent.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getForegroundBasicColor(jcall!(geographicMapInterface)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0); };
        { let java_receiver = self.downgradeGameNotificationEvent.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getForegroundBasicColor(jcall!(geographicMapInterface)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0); };
    }
    

    pub fn isSelected(&mut self, mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) -> bool {
        if jcall!(self.selectedRTSLayersList).contains(crate::java::lang::JavaSelf::java_box_reference(rtsLayer.clone())) {
            return true;
        } else {
            return false;
        }
    }
    

    // throws Exception
    pub fn upgrade(&mut self) {
        let mut anyChanged: bool = false;
        for index in (0..={ let java_bound = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.selectedRTSLayersList)) } - 1; java_bound }).rev() {
            let mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>> = { let erased = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.selectedRTSLayersList), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::layer::RTSLayer::RTSLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>) }) };
            if { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::isUpgradeable(jcall!(rtsLayer)) } {
                let mut capital: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::capital::Capital::CapitalDyn>>> = jcall!(self.rtsPlayerLayerInterface).getCapital();
                let mut upgradeCost: i32 = { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::getUpgradeCost(jcall!(rtsLayer)) };
                if upgradeCost <= jcall!(capital).getTotalMoney() {
                    anyChanged = true;
                    { let java_receiver = self.rtsPlayerLayerInterface.clone(); let java_arguments = ({ let java_argument = UpgradeSound::getInstance(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
                    { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::upgrade(jcall!(rtsLayer)) };
                    jcall!(capital).removeMoney(upgradeCost.clone());
                    if !jcall!(self.rtsPlayerLayerInterface).implmentsArtificialIntelligenceCompositeInterface() {
                        { let java_arguments = (self.upgradeGameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(GameNotificationEventHandler::getInstance()), java_arguments.0) };
                    }
                } else {
                    { let java_receiver = self.rtsPlayerLayerInterface.clone(); let java_arguments = ({ let java_argument = ErrorSound::getInstance(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
                    if !jcall!(self.rtsPlayerLayerInterface).implmentsArtificialIntelligenceCompositeInterface() {
                        { let java_arguments = (self.noMoneyGameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(GameNotificationEventHandler::getInstance()), java_arguments.0) };
                    }
                }
            }
        }
        if anyChanged {
            let mut rtsPlayerGameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>>> = ((jcall!(self.rtsPlayerLayerInterface).getPlayerGameInput()).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class")));
            jcall!(rtsPlayerGameInput).updatePaintable();
        }
    }
    

    // throws Exception
    pub fn downgrade(&mut self) {
        let mut anyChanged: bool = false;
        {
            let mut index: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.selectedRTSLayersList)) };
            while { index -= 1; index } >= 0 {
            let mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>> = { let erased = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.selectedRTSLayersList), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::layer::RTSLayer::RTSLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>) }) };
            if { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::isDowngradeable(jcall!(rtsLayer)) } {
                anyChanged = true;
                { let java_receiver = self.rtsPlayerLayerInterface.clone(); let java_arguments = ({ let java_argument = DowngradeSound::getInstance(); java_argument },); jcall!(java_receiver).add(java_arguments.0); };
                let mut downgradeCost: i32 = { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::getDowngradeCost(jcall!(rtsLayer)) };
                { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::downgrade(jcall!(rtsLayer)) };
                let mut capital: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::capital::Capital::CapitalDyn>>> = jcall!(self.rtsPlayerLayerInterface).getCapital();
                jcall!(capital).addMoney(downgradeCost.clone());
                if !jcall!(self.rtsPlayerLayerInterface).implmentsArtificialIntelligenceCompositeInterface() {
                    { let java_arguments = (self.downgradeGameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(GameNotificationEventHandler::getInstance()), java_arguments.0) };
                }
            }
            }
        }
        if anyChanged {
            let mut rtsPlayerGameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>>> = ((jcall!(self.rtsPlayerLayerInterface).getPlayerGameInput()).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class")));
            jcall!(rtsPlayerGameInput).updatePaintable();
        }
    }
    

    pub fn initInputProcessors(&mut self) {
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM1.with(Clone::clone)) as usize; self.inputProcessorArray[java_index] = SelectedRTSLayersPlayerUpgradeGameInputProcessor::new(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::input::SelectedRTSLayersPlayerGameInput::SelectedRTSLayersPlayerGameInput>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>); };
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM3.with(Clone::clone)) as usize; self.inputProcessorArray[java_index] = SelectedRTSLayersPlayerDowngradeGameInputProcessor::new(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::input::SelectedRTSLayersPlayerGameInput::SelectedRTSLayersPlayerGameInput>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>); };
        crate::org::allbinary::game::input::GameInputProcessorUtil::GameInputProcessorUtil::init(&mut self.inputProcessorArray);
    }
    

    // throws Exception
    pub fn processInputKey(&mut self, mut key: i32) {
        if !crate::java::lang::JavaSelf::java_is_null(&(self.selectedRTSLayersList)) {
            { let java_receiver = self.inputProcessorArray[(key) as usize].clone(); let java_arguments = ({ let java_argument = AllBinaryGameLayerManager::getNullInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>); java_argument }, crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent_NONE.with(Clone::clone).clone(),); jcall!(java_receiver).processEvent(java_arguments.0, java_arguments.1); };
        }
    }
    

    // throws Exception
    pub fn processInput(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.list)) };
            let mut key: i32 = 0;
            for index in (0..size) {
                let mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>> = { let java_object = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.list), java_arguments.0) }).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<GameKeyEvent, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<GameKeyEvent>>>>().expect("ClassCastException").clone() }) };
                key = { let java_value = (jcall!(gameKeyEvent).getKey()).clone(); java_value };
                self.processInputKey(key.clone());
            }
            if self.isSingleKeyProcessing {
                self.clear();
            } else {
                self.update();
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameInputStrings).PROCESS_INPUT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn getSelectedBasicArrayList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        return self.selectedRTSLayersList.clone();
    }
    

    pub fn addSelectedRTSLayer(&mut self, mut selectedLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) {
        self.paintSelectedRTSLayersList = { let java_value = (jcall!(BasicArrayListUtil::getInstance()).getImmutableInstance()).clone(); java_value };
        if match (&selectedLayer, &CollidableDestroyableDamageableLayer::getNullInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            self.deselectAll();
            { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(self.selectedRTSLayersList)) };
        } else {
            if !jcall!(self.selectedRTSLayersList).contains(crate::java::lang::JavaSelf::java_box_reference(selectedLayer.clone())) {
                { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(selectedLayer.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(self.selectedRTSLayersList), java_arguments.0) };
            }
        }
        self.paintSelectedRTSLayersList = self.selectedRTSLayersList.clone();
    }
    

    pub fn setSelectedRTSLayer(&mut self, mut selectedLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>>) {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(String::from("Selected Layer: "));
        if !crate::java::lang::JavaSelf::java_is_null(&(selectedLayer)) {
            { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::getName(jcall!(selectedLayer)) }; java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        }
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setSelectedRTSLayer"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        self.paintSelectedRTSLayersList = { let java_value = (jcall!(BasicArrayListUtil::getInstance()).getImmutableInstance()).clone(); java_value };
        crate::org::allbinary::logic::util::visitor::VisitorInterface::VisitorInterface::visit(&mut *jcall!(self.selectRTSLayerVisitorInterface), crate::java::lang::JavaSelf::java_box_reference(selectedLayer.clone()));
        self.deselectAll();
        if { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.selectedRTSLayersList)) } > 0 {
            { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(self.getPreSelectedRTSLayersList())) };
            let mut tempList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = self.getPreSelectedRTSLayersList();
            self.preSelectedRTSLayersList = self.selectedRTSLayersList.clone();
            self.selectedRTSLayersList = tempList.clone();
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("Preselected: ")).append({ let java_argument = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::toString(jcall!(self.preSelectedRTSLayersList)) }; java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setSelectedRTSLayer"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        }
        if !match (&selectedLayer, &CollidableDestroyableDamageableLayer::getNullInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(selectedLayer.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(self.selectedRTSLayersList), java_arguments.0) };
        }
        self.paintSelectedRTSLayersList = self.selectedRTSLayersList.clone();
    }
    

    pub fn getLastSelectedRtsLayer(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>> {
        if self.isAnyRTSLayerSelected() {
            return { let erased = ({ let java_arguments = ({ let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.selectedRTSLayersList)) } - 1,); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.selectedRTSLayersList), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>) }) };
        } else {
            return CollidableDestroyableDamageableLayer::getNullInstance();
        }
    }
    

    pub fn selectAllPreselected(&mut self) {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(String::from("Select all Preselected: "));
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::toString(jcall!(self.preSelectedRTSLayersList)) }; java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("selectAllPreselected"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        for index in (0..={ let java_bound = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.preSelectedRTSLayersList)) } - 1; java_bound }).rev() {
            let mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>> = { let erased = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.preSelectedRTSLayersList), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::layer::RTSLayer::RTSLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>) }) };
            jcall!(rtsLayer).select();
        }
    }
    

    pub fn deselectAllPreselected(&mut self) {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(String::from("Deselect all Preselected: "));
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::toString(jcall!(self.preSelectedRTSLayersList)) }; java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("deselectAllPreselected"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        for index in (0..={ let java_bound = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.preSelectedRTSLayersList)) } - 1; java_bound }).rev() {
            let mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>> = { let erased = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.preSelectedRTSLayersList), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::layer::RTSLayer::RTSLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>) }) };
            jcall!(rtsLayer).deselect();
        }
        { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(self.preSelectedRTSLayersList)) };
    }
    

    pub fn deselectAll(&mut self) {
        for index in (0..={ let java_bound = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.selectedRTSLayersList)) } - 1; java_bound }).rev() {
            let mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>> = { let erased = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.selectedRTSLayersList), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::layer::RTSLayer::RTSLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>) }) };
            jcall!(rtsLayer).deselect();
        }
    }
    

    pub fn isAnyRTSLayerSelected(&mut self) -> bool {
        if { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.selectedRTSLayersList)) } == 0 {
            return false;
        }
        return true;
    }
    

    pub fn getPaintSelectedRTSLayersList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        return self.paintSelectedRTSLayersList.clone();
    }
    

    pub fn getPreSelectedRTSLayersList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        return self.preSelectedRTSLayersList.clone();
    }
    

    // throws Exception
    pub fn processInputOnReference(mut sharedReceiver: Option<Rc<RefCell<SelectedRTSLayersPlayerGameInput>>>, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(({ let java_field = jcall!(sharedReceiver).list.clone(); java_field }))) };
            let mut key: i32 = 0;
            for index in (0..size) {
                let mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>> = { let java_object = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(({ let java_field = jcall!(sharedReceiver).list.clone(); java_field })), java_arguments.0) }).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<GameKeyEvent, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<GameKeyEvent>>>>().expect("ClassCastException").clone() }) };
                key = { let java_value = (jcall!(gameKeyEvent).getKey()).clone(); java_value };
                jcall!(sharedReceiver).processInputKey(key.clone());
            }
            if ({ let java_field = jcall!(sharedReceiver).isSingleKeyProcessing.clone(); java_field }) {
                { let java_arguments = (); crate::org::allbinary::game::input::GameInput::GameInputDyn::clear(jcall!(sharedReceiver)) };
            } else {
                { let java_arguments = (); crate::org::allbinary::game::input::GameInput::GameInputDyn::update(jcall!(sharedReceiver)) };
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(({ let java_field = jcall!(sharedReceiver).logUtil.clone(); java_field })).put(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).commonStrings.clone(); java_field })).EXCEPTION.clone(); java_field }).clone(), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).gameInputStrings.clone(); java_field })).PROCESS_INPUT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::DownGameKeyEventListenerInterface::DownGameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::DownGameKeyEventListenerInterface::DownGameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::GameKeyEventListenerInterface::GameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::GameKeyEventListenerInterface::GameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::PressGameKeyEventListenerInterface::PressGameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::PressGameKeyEventListenerInterface::PressGameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::UpGameKeyEventListenerInterface::UpGameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::UpGameKeyEventListenerInterface::UpGameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " SelectedRTSLayersPlayerGameInput PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " SelectedRTSLayersPlayerGameInput PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " SelectedRTSLayersPlayerGameInput PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: PlayerGameInput::default_struct(),
            inputProcessorArray: Vec::new(),
            list: None,
            isSingleKeyProcessing: false,
            selectedRTSLayersList: None,
            preSelectedRTSLayersList: None,
            paintSelectedRTSLayersList: None,
            rtsPlayerLayerInterface: None,
            selectRTSLayerVisitorInterface: None,
            upgradeGameNotificationEvent: None,
            noMoneyGameNotificationEvent: None,
            downgradeGameNotificationEvent: None,
        }
    }
}
impl std::ops::Deref for SelectedRTSLayersPlayerGameInput {
    type Target = PlayerGameInput;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for SelectedRTSLayersPlayerGameInput {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::input::GameInput::GameInputDyn for SelectedRTSLayersPlayerGameInput {
    fn as_GameInput(&self) -> &crate::org::allbinary::game::input::GameInput::GameInput { &self.base.base }
    fn as_GameInput_mut(&mut self) -> &mut crate::org::allbinary::game::input::GameInput::GameInput { &mut self.base.base }
}
impl crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn for SelectedRTSLayersPlayerGameInput {
    fn as_PlayerGameInput(&self) -> &crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput { &self.base }
    fn as_PlayerGameInput_mut(&mut self) -> &mut crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput { &mut self.base }
}


