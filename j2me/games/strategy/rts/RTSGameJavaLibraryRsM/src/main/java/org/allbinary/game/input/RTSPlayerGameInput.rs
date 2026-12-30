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
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInput;
use crate::org::allbinary::game::layer::RTSLayer::RTSLayer;
use crate::org::allbinary::game::layer::RTSLayerInfoPaintable::RTSLayerInfoPaintable;
use crate::org::allbinary::game::layer::RTSPlayerLayerInterface::RTSPlayerLayerInterface;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::InputFeatureFactory::InputFeatureFactory;
use crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvas;
use crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent;
use crate::org::allbinary::game::input::form::NullRTSFormInputFactory::NullRTSFormInputFactory;
use crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManager;
use crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayer;
use crate::org::allbinary::game::layer::NullRTSLayer::NullRTSLayer;
use crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayer;
use crate::org::allbinary::graphics::GPoint::GPoint;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::displayable::event::DisplayChangeEvent::DisplayChangeEvent;
use crate::org::allbinary::input::motion::gesture::observer::MotionGestureEvent::MotionGestureEvent;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::media::audio::SecondaryPlayerQueueFactory::SecondaryPlayerQueueFactory;
use crate::org::allbinary::media::audio::SelectSound::SelectSound;
use crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPosition;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCompositeInterface::GeographicMapCompositeInterface;
use crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMapCellPositionFactory::SimpleGeographicMapCellPositionFactory;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::java::lang::Exception::*;
use super::PlayerGameInput::PlayerGameInput;
use super::GameInputProcessor::GameInputProcessor;
use super::ScrollMapPlayerGameInput::ScrollMapPlayerGameInput;
use super::SelectedRTSLayersPlayerGameInput::SelectedRTSLayersPlayerGameInput;
use super::LayerPositionFinderInterface::LayerPositionFinderInterface;
use super::SelectRTSLayerVisitorFactoryInterface::SelectRTSLayerVisitorFactoryInterface;
use super::RTSPlayerLeftGameInputProcessor::RTSPlayerLeftGameInputProcessor;
use super::RTSPlayerRightGameInputProcessor::RTSPlayerRightGameInputProcessor;
use super::RTSPlayerFireGameInputProcessor::RTSPlayerFireGameInputProcessor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct RTSPlayerGameInput {
    pub base: PlayerGameInput,
    pub inputProcessorArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>>>,
    pub removeInputProcessorArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>>>,
    pub inputList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub isSingleKeyProcessing: bool,
    pub gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>,
    pub motionGestureInputList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub scrollPlayerGameInput: Option<Rc<RefCell<ScrollMapPlayerGameInput>>>,
    pub selectedRTSLayerPlayerGameInput: Option<Rc<RefCell<SelectedRTSLayersPlayerGameInput>>>,
    pub towerInfoPaintable: Option<Rc<RefCell<RTSLayerInfoPaintable>>>,
    pub rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>,
    pub layerPositionFinderInterface: Option<Rc<RefCell<dyn LayerPositionFinderInterface>>>,
    pub selectedRtsFormInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>>>,
}

impl crate::org::allbinary::game::input::event::DownGameKeyEventListenerInterface::DownGameKeyEventListenerInterface for RTSPlayerGameInput {
    fn onDownGameKeyEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onDownGameKeyEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}
impl crate::org::allbinary::game::input::event::GameKeyEventListenerInterface::GameKeyEventListenerInterface for RTSPlayerGameInput {
}
impl crate::org::allbinary::game::input::event::PressGameKeyEventListenerInterface::PressGameKeyEventListenerInterface for RTSPlayerGameInput {
    fn onPressGameKeyEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onPressGameKeyEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}
impl crate::org::allbinary::game::input::event::UpGameKeyEventListenerInterface::UpGameKeyEventListenerInterface for RTSPlayerGameInput {
    fn onUpGameKeyEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onUpGameKeyEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for RTSPlayerGameInput {
    fn onEvent(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}

impl RTSPlayerGameInput {
    

    pub fn new_struct(mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>, mut inputList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut playerInputId: i32, mut towerInfoPaintable: Option<Rc<RefCell<RTSLayerInfoPaintable>>>, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerPositionFinderInterface: Option<Rc<RefCell<dyn LayerPositionFinderInterface>>>, mut selectRTSLayerVisitorFactoryInterface: Option<Rc<RefCell<dyn SelectRTSLayerVisitorFactoryInterface>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(gameCanvas, inputList, playerInputId, towerInfoPaintable, rtsPlayerLayerInterface, layerPositionFinderInterface, selectRTSLayerVisitorFactoryInterface);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>, mut inputList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut playerInputId: i32, mut towerInfoPaintable: Option<Rc<RefCell<RTSLayerInfoPaintable>>>, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerPositionFinderInterface: Option<Rc<RefCell<dyn LayerPositionFinderInterface>>>, mut selectRTSLayerVisitorFactoryInterface: Option<Rc<RefCell<dyn SelectRTSLayerVisitorFactoryInterface>>>) {
        let this: &mut Self = self;
    this.base = PlayerGameInput::new_struct(inputList.clone(), BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayListD::BasicArrayListDDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>), playerInputId.clone());
        this.inputProcessorArray = vec![None; (({ let java_field = jcall!(InputFactory::InputFactory::getInstance()).MAX.clone(); java_field })) as usize];
        this.removeInputProcessorArray = vec![None; (({ let java_field = jcall!(InputFactory::InputFactory::getInstance()).MAX.clone(); java_field })) as usize];
        this.isSingleKeyProcessing = ({ let java_value = jcall!(Features::getInstance()).isFeature(({ let java_field = jcall!(InputFeatureFactory::getInstance()).SINGLE_KEY_REPEAT_PRESS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)); java_value }) || jcall!(Features::getInstance()).isFeature(({ let java_field = jcall!(InputFeatureFactory::getInstance()).SINGLE_KEY_PRESS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>));
        this.motionGestureInputList = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this.selectedRtsFormInput = NullRTSFormInputFactory::getInstance();
        // super(...) is in the struct literal above
        { let java_arguments = (); crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn::initInputProcessors(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) };
        this.gameCanvas = gameCanvas.clone();
        this.inputList = inputList.clone();
        this.towerInfoPaintable = towerInfoPaintable.clone();
        this.rtsPlayerLayerInterface = rtsPlayerLayerInterface.clone();
        this.selectedRTSLayerPlayerGameInput = SelectedRTSLayersPlayerGameInput::new({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn::getRTSLayerInfoPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) }; java_argument }, { let java_argument = { let java_arguments = (); crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn::getRtsPlayerLayerInterface(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) }; java_argument }, this.inputList.clone(), playerInputId.clone(), selectRTSLayerVisitorFactoryInterface.clone());
        if !match (&this.rtsPlayerLayerInterface, &crate::org::allbinary::game::layer::NullRTSLayer::NullRTSLayer_NULL_RTS_LAYER.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_arguments = ({ let java_argument = jcall!(this.rtsPlayerLayerInterface).getRTSFormInput(); java_argument },); crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn::setSelectedRtsFormInput(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        }
        let mut geographicMapCompositeInterface: Option<Rc<RefCell<dyn GeographicMapCompositeInterface>>> = { let reference = ({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getLayerManager(jcall!(this.gameCanvas)) }).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn GeographicMapCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        let mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>> = jcall!(geographicMapCompositeInterface).getGeographicMapInterface()[(0) as usize].clone();
        this.scrollPlayerGameInput = ScrollMapPlayerGameInput::new(geographicMapInterface.clone(), this.inputList.clone(), playerInputId.clone());
        this.layerPositionFinderInterface = layerPositionFinderInterface.clone();
    }

    pub fn new(mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>, mut inputList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut playerInputId: i32, mut towerInfoPaintable: Option<Rc<RefCell<RTSLayerInfoPaintable>>>, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerPositionFinderInterface: Option<Rc<RefCell<dyn LayerPositionFinderInterface>>>, mut selectRTSLayerVisitorFactoryInterface: Option<Rc<RefCell<dyn SelectRTSLayerVisitorFactoryInterface>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(gameCanvas, inputList, playerInputId, towerInfoPaintable, rtsPlayerLayerInterface, layerPositionFinderInterface, selectRTSLayerVisitorFactoryInterface);
        this
    }
    

    // throws Exception
    pub fn setAllBinaryGameLayerManager(&mut self, mut allBinaryGameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>) {
        jcall!(self.selectedRTSLayerPlayerGameInput).setAllBinaryGameLayerManager(allBinaryGameLayerManager.clone());
        if !match (&self.selectedRtsFormInput, &NullRTSFormInputFactory::getInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            jcall!(self.selectedRtsFormInput).setAllBinaryGameLayerManager(allBinaryGameLayerManager.clone());
        }
    }
    

    pub fn onDisplayChangeEvent(&mut self, mut displayChangeEvent: Option<Rc<RefCell<DisplayChangeEvent>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("onDisplayChangeEvent"));
            { let java_arguments = (); crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn::update(jcall!({ let java_arguments = (); crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn::getRTSLayerInfoPaintable(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) })) };
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("onDisplayChangeEvent"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // throws Exception
    pub fn left(&mut self) {
        jcall!({ let receiver = jcall!(self.rtsPlayerLayerInterface).getCurrentScrollSelectionForm(); receiver }).processInputKey(crate::javax::microedition::lcdui::Canvas::Canvas_LEFT.with(Clone::clone).clone());
    }
    

    // throws Exception
    pub fn right(&mut self) {
        jcall!({ let receiver = jcall!(self.rtsPlayerLayerInterface).getCurrentScrollSelectionForm(); receiver }).processInputKey(crate::javax::microedition::lcdui::Canvas::Canvas_RIGHT.with(Clone::clone).clone());
    }
    

    pub fn initInputProcessors(&mut self) {
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_LEFT.with(Clone::clone)) as usize; self.inputProcessorArray[java_index] = RTSPlayerLeftGameInputProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>); };
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM0.with(Clone::clone)) as usize; self.inputProcessorArray[java_index] = { let java_value = (self.inputProcessorArray[(crate::javax::microedition::lcdui::Canvas::Canvas_LEFT.with(Clone::clone)) as usize]).clone(); java_value }.clone(); };
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_RIGHT.with(Clone::clone)) as usize; self.inputProcessorArray[java_index] = RTSPlayerRightGameInputProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>); };
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_KEY_POUND.with(Clone::clone)) as usize; self.inputProcessorArray[java_index] = { let java_value = (self.inputProcessorArray[(crate::javax::microedition::lcdui::Canvas::Canvas_RIGHT.with(Clone::clone)) as usize]).clone(); java_value }.clone(); };
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM1.with(Clone::clone)) as usize; self.removeInputProcessorArray[java_index] = RTSPlayerFireGameInputProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>); };
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM3.with(Clone::clone)) as usize; self.removeInputProcessorArray[java_index] = { let java_value = (self.removeInputProcessorArray[(crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM1.with(Clone::clone)) as usize]).clone(); java_value }.clone(); };
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM3.with(Clone::clone)) as usize; self.removeInputProcessorArray[java_index] = { let java_value = (self.removeInputProcessorArray[(crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM1.with(Clone::clone)) as usize]).clone(); java_value }.clone(); };
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_LEFT.with(Clone::clone)) as usize; self.removeInputProcessorArray[java_index] = { let java_value = (self.removeInputProcessorArray[(crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM1.with(Clone::clone)) as usize]).clone(); java_value }.clone(); };
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_RIGHT.with(Clone::clone)) as usize; self.removeInputProcessorArray[java_index] = { let java_value = (self.removeInputProcessorArray[(crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM1.with(Clone::clone)) as usize]).clone(); java_value }.clone(); };
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM0.with(Clone::clone)) as usize; self.removeInputProcessorArray[java_index] = { let java_value = (self.removeInputProcessorArray[(crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM1.with(Clone::clone)) as usize]).clone(); java_value }.clone(); };
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_KEY_POUND.with(Clone::clone)) as usize; self.removeInputProcessorArray[java_index] = { let java_value = (self.removeInputProcessorArray[(crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM1.with(Clone::clone)) as usize]).clone(); java_value }.clone(); };
        crate::org::allbinary::game::input::GameInputProcessorUtil::GameInputProcessorUtil::init(&mut self.inputProcessorArray);
        crate::org::allbinary::game::input::GameInputProcessorUtil::GameInputProcessorUtil::init(&mut self.removeInputProcessorArray);
    }
    

    // throws Exception
    pub fn processInput(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            { let java_arguments = (layerManager.clone(),); crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn::processMotionInput(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
            let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.inputList)) };
            let mut key: i32 = 0;
            for index in (0..size) {
                let mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>> = { let java_object = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.inputList), java_arguments.0) }).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<GameKeyEvent, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<GameKeyEvent>>>>().expect("ClassCastException").clone() }) };
                key = { let java_value = (jcall!(gameKeyEvent).getKey()).clone(); java_value };
                jcall!({ let java_arguments = (); crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn::getScrollPlayerGameInput(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).processInputKey(key.clone());
                jcall!({ let java_arguments = (); crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn::getSelectedBuildingPlayerGameInput(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).processInputKey(key.clone());
                jcall!(self.inputProcessorArray[(key) as usize]).processEvent(layerManager.clone(), gameKeyEvent.clone());
                jcall!(self.removeInputProcessorArray[(key) as usize]).processEvent(layerManager.clone(), gameKeyEvent.clone());
            }
            if { let java_arguments = (); crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn::isIsSingleKeyProcessing(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
                { let java_arguments = (); crate::org::allbinary::game::input::GameInput::GameInputDyn::clear(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            } else {
                { let java_arguments = (); crate::org::allbinary::game::input::GameInput::GameInputDyn::update(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameInputStrings).PROCESS_INPUT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    // throws Exception
    pub fn processMotionInput(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
    }
    

    // throws Exception
    pub fn select(&mut self, mut motionGestureEvent: Option<Rc<RefCell<MotionGestureEvent>>>) {
        let mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = jcall!(motionGestureEvent).getCurrentPoint();
        let mut geographicMapCompositeInterface: Option<Rc<RefCell<dyn GeographicMapCompositeInterface>>> = { let reference = ({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getLayerManager(jcall!(self.gameCanvas)) }).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn GeographicMapCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        let mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>> = jcall!(geographicMapCompositeInterface).getGeographicMapInterface()[(0) as usize].clone();
        let mut allBinaryTiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>> = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(geographicMapInterface)) };
        let mut x: i32 = ({ let java_value = jcall!(point).getX(); java_value }) + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!(allBinaryTiledLayer)) };
        let mut y: i32 = ({ let java_value = jcall!(point).getY(); java_value }) + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!(allBinaryTiledLayer)) };
        let mut geographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> = { let java_arguments = (x.clone(), y.clone(),); crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::getCellPositionAtXYNoThrow(jcall!(geographicMapInterface), java_arguments.0, java_arguments.1) };
        if !match (&geographicMapCellPosition, &crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMapCellPositionFactory::SimpleGeographicMapCellPositionFactory_NULL_GEOGRAPHIC_MAP_CELL_POSITION.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            jcall!(SecondaryPlayerQueueFactory::getInstance()).add({ let java_argument = SelectSound::getInstance(); java_argument });
            let mut layer: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> = jcall!(self.layerPositionFinderInterface).getLayerInterface(geographicMapCellPosition.clone());
            if match (&layer, &crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer_NULL_ALLBINARY_LAYER.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                layer = { let java_value = (CollidableDestroyableDamageableLayer::getNullInstance()).clone(); java_value }.map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>);
            } else {
                geographicMapCellPosition = { let java_value = ({ let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!(layer)) }; java_argument }, { let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!(layer)) }; java_argument },); crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::getCellPositionAtXY(jcall!(geographicMapInterface), java_arguments.0, java_arguments.1) }).clone(); java_value };
            }
            let mut foundRTSLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>> = (layer).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
            { let java_arguments = (foundRTSLayer.clone(), geographicMapCellPosition.clone(),); crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn::setSelectedRTSLayer(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
        } else {
            let mut commonLabels: Option<Rc<RefCell<CommonLabels>>> = CommonLabels::getInstance();
            { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("Off Of Map -")).append(({ let java_field = jcall!(commonLabels).WIDTH_LABEL.clone(); java_field }).clone()).appendint({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(allBinaryTiledLayer)) }; java_argument }).append(({ let java_field = jcall!(commonLabels).HEIGHT_LABEL.clone(); java_field }).clone()).appendint({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(allBinaryTiledLayer)) }; java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("select"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        }
    }
    

    // throws Exception
    pub fn setSelectedRTSLayer(&mut self, mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>>, mut geographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) {
        jcall!({ let java_arguments = (); crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn::getSelectedBuildingPlayerGameInput(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).setSelectedRTSLayer(rtsLayer.clone());
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        let mut geographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> = jcall!({ let java_arguments = (); crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn::getSelectedRtsFormInput(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).getSelectedGeographicCellPosition();
        let mut geographicMapCompositeInterface: Option<Rc<RefCell<dyn GeographicMapCompositeInterface>>> = { let reference = ({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getLayerManager(jcall!(self.gameCanvas)) }).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn GeographicMapCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        let mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>> = jcall!(geographicMapCompositeInterface).getGeographicMapInterface()[(0) as usize].clone();
        let mut allBinaryTiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>> = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(geographicMapInterface)) };
        { let java_receiver = graphics.clone(); let java_arguments = (jcall!(({ let java_field = jcall!(BasicColorFactory::getInstance()).GREEN.clone(); java_field })).intValue(),); jcall!(java_receiver).setColor(java_arguments.0); };
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = jcall!({ let java_arguments = (); crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn::getSelectedBuildingPlayerGameInput(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).getPaintSelectedRTSLayersList();
        let mut width: i32 = 0;
        let mut height: i32 = 0;
        if { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(list)) } > 0 {
            for index in (0..={ let java_bound = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(list)) } - 1; java_bound }).rev() {
                let mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>> = { let erased = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(list), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::layer::RTSLayer::RTSLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>) }) };
                width = { let java_value = ({ let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(rtsLayer)) }).clone(); java_value };
                height = { let java_value = ({ let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(rtsLayer)) }).clone(); java_value };
                { let java_receiver = graphics.clone(); let java_arguments = ({ let java_argument = ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!(rtsLayer)) }; java_value }) - { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!(allBinaryTiledLayer)) }; java_argument }, ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!(rtsLayer)) }; java_value }) - { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!(allBinaryTiledLayer)) }, width.clone(), height.clone(),); jcall!(java_receiver).drawRect(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
            }
        } else if !match (&geographicMapCellPosition, &crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMapCellPositionFactory::SimpleGeographicMapCellPositionFactory_NULL_GEOGRAPHIC_MAP_CELL_POSITION.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            let mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = jcall!(geographicMapCellPosition).getPoint();
            width = { let java_value = (jcall!(allBinaryTiledLayer).getCellWidth()).clone(); java_value };
            height = { let java_value = (jcall!(allBinaryTiledLayer).getCellHeight()).clone(); java_value };
            { let java_receiver = graphics.clone(); let java_arguments = ({ let java_argument = ({ let java_value = jcall!(point).getX(); java_value }) - { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!(allBinaryTiledLayer)) }; java_argument }, ({ let java_value = jcall!(point).getY(); java_value }) - { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!(allBinaryTiledLayer)) }, width.clone(), height.clone(),); jcall!(java_receiver).drawRect(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
        }
    }
    

    pub fn updatePaintable(&mut self) {
    }
    

    pub fn getSelectedBuildingPlayerGameInput(&mut self) -> Option<Rc<RefCell<SelectedRTSLayersPlayerGameInput>>> {
        return self.selectedRTSLayerPlayerGameInput.clone();
    }
    

    pub fn getSelectedRtsFormInput(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>>> {
        return self.selectedRtsFormInput.clone();
    }
    

    pub fn setSelectedRtsFormInput(&mut self, mut selectedRtsFormInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>>>) {
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("RTSFormInput: ")).append({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java::lang::JavaSelf::java_box_reference(selectedRtsFormInput.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setSelectedRtsFormInput"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        self.selectedRtsFormInput = selectedRtsFormInput.clone();
    }
    

    pub fn getRtsPlayerLayerInterface(&mut self) -> Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>> {
        return self.rtsPlayerLayerInterface.clone();
    }
    

    pub fn getRTSLayerInfoPaintable(&mut self) -> Option<Rc<RefCell<RTSLayerInfoPaintable>>> {
        return self.towerInfoPaintable.clone();
    }
    

    pub fn getMotionGestureInputList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        return self.motionGestureInputList.clone();
    }
    

    pub fn getGameCanvas(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>> {
        return self.gameCanvas.clone();
    }
    

    pub fn isIsSingleKeyProcessing(&mut self) -> bool {
        return self.isSingleKeyProcessing.clone();
    }
    

    pub fn getScrollPlayerGameInput(&mut self) -> Option<Rc<RefCell<ScrollMapPlayerGameInput>>> {
        return self.scrollPlayerGameInput.clone();
    }
    

    // throws Exception
    pub fn processInputOnReference(mut sharedReceiver: Option<Rc<RefCell<dyn RTSPlayerGameInputDyn>>>, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(sharedReceiver).processMotionInput(layerManager.clone());
            let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(({ let java_field = jcall!(sharedReceiver).as_RTSPlayerGameInput_mut().inputList.clone(); java_field }))) };
            let mut key: i32 = 0;
            for index in (0..size) {
                let mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>> = { let java_object = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(({ let java_field = jcall!(sharedReceiver).as_RTSPlayerGameInput_mut().inputList.clone(); java_field })), java_arguments.0) }).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<GameKeyEvent, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<GameKeyEvent>>>>().expect("ClassCastException").clone() }) };
                key = { let java_value = (jcall!(gameKeyEvent).getKey()).clone(); java_value };
                jcall!({ let receiver = jcall!(sharedReceiver).getScrollPlayerGameInput(); receiver }).processInputKey(key.clone());
                jcall!({ let receiver = jcall!(sharedReceiver).getSelectedBuildingPlayerGameInput(); receiver }).processInputKey(key.clone());
                { let processor = (jcall!(sharedReceiver).as_RTSPlayerGameInput_mut().inputProcessorArray[(key) as usize]).clone(); jcall!(processor).processEvent(layerManager.clone(), gameKeyEvent.clone()); };
                { let processor = (jcall!(sharedReceiver).as_RTSPlayerGameInput_mut().removeInputProcessorArray[(key) as usize]).clone(); jcall!(processor).processEvent(layerManager.clone(), gameKeyEvent.clone()); };
            }
            if jcall!(sharedReceiver).isIsSingleKeyProcessing() {
                { let java_arguments = (); crate::org::allbinary::game::input::GameInput::GameInputDyn::clear(jcall!(sharedReceiver)) };
            } else {
                { let java_arguments = (); crate::org::allbinary::game::input::GameInput::GameInputDyn::update(jcall!(sharedReceiver)) };
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(({ let java_field = jcall!(sharedReceiver).as_RTSPlayerGameInput_mut().logUtil.clone(); java_field })).put(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_RTSPlayerGameInput_mut().commonStrings.clone(); java_field })).EXCEPTION.clone(); java_field }).clone(), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).as_RTSPlayerGameInput_mut().gameInputStrings.clone(); java_field })).PROCESS_INPUT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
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
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " RTSPlayerGameInput PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " RTSPlayerGameInput PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " RTSPlayerGameInput PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: PlayerGameInput::default_struct(),
            inputProcessorArray: Vec::new(),
            removeInputProcessorArray: Vec::new(),
            inputList: None,
            isSingleKeyProcessing: false,
            gameCanvas: None,
            motionGestureInputList: None,
            scrollPlayerGameInput: None,
            selectedRTSLayerPlayerGameInput: None,
            towerInfoPaintable: None,
            rtsPlayerLayerInterface: None,
            layerPositionFinderInterface: None,
            selectedRtsFormInput: None,
        }
    }
}
impl std::ops::Deref for RTSPlayerGameInput {
    type Target = PlayerGameInput;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for RTSPlayerGameInput {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait RTSPlayerGameInputDyn: crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn {
    fn as_RTSPlayerGameInput(&self) -> &RTSPlayerGameInput;
    fn as_RTSPlayerGameInput_mut(&mut self) -> &mut RTSPlayerGameInput;
    fn setAllBinaryGameLayerManager(&mut self, mut allBinaryGameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>) { RTSPlayerGameInput::setAllBinaryGameLayerManager(self.as_RTSPlayerGameInput_mut(), allBinaryGameLayerManager) }
    fn onDisplayChangeEvent(&mut self, mut displayChangeEvent: Option<Rc<RefCell<DisplayChangeEvent>>>) { RTSPlayerGameInput::onDisplayChangeEvent(self.as_RTSPlayerGameInput_mut(), displayChangeEvent) }
    fn left(&mut self) { RTSPlayerGameInput::left(self.as_RTSPlayerGameInput_mut()) }
    fn right(&mut self) { RTSPlayerGameInput::right(self.as_RTSPlayerGameInput_mut()) }
    fn initInputProcessors(&mut self) { RTSPlayerGameInput::initInputProcessors(self.as_RTSPlayerGameInput_mut()) }
    fn processInput(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { RTSPlayerGameInput::processInput(self.as_RTSPlayerGameInput_mut(), layerManager) }
    fn processMotionInput(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { RTSPlayerGameInput::processMotionInput(self.as_RTSPlayerGameInput_mut(), layerManager) }
    fn select(&mut self, mut motionGestureEvent: Option<Rc<RefCell<MotionGestureEvent>>>) { RTSPlayerGameInput::select(self.as_RTSPlayerGameInput_mut(), motionGestureEvent) }
    fn setSelectedRTSLayer(&mut self, mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>>, mut geographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) { RTSPlayerGameInput::setSelectedRTSLayer(self.as_RTSPlayerGameInput_mut(), rtsLayer, geographicMapCellPosition) }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { RTSPlayerGameInput::paint(self.as_RTSPlayerGameInput_mut(), graphics) }
    fn updatePaintable(&mut self) { RTSPlayerGameInput::updatePaintable(self.as_RTSPlayerGameInput_mut()) }
    fn getSelectedBuildingPlayerGameInput(&mut self) -> Option<Rc<RefCell<SelectedRTSLayersPlayerGameInput>>> { RTSPlayerGameInput::getSelectedBuildingPlayerGameInput(self.as_RTSPlayerGameInput_mut()) }
    fn getSelectedRtsFormInput(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>>> { RTSPlayerGameInput::getSelectedRtsFormInput(self.as_RTSPlayerGameInput_mut()) }
    fn setSelectedRtsFormInput(&mut self, mut selectedRtsFormInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>>>) { RTSPlayerGameInput::setSelectedRtsFormInput(self.as_RTSPlayerGameInput_mut(), selectedRtsFormInput) }
    fn getRtsPlayerLayerInterface(&mut self) -> Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>> { RTSPlayerGameInput::getRtsPlayerLayerInterface(self.as_RTSPlayerGameInput_mut()) }
    fn getRTSLayerInfoPaintable(&mut self) -> Option<Rc<RefCell<RTSLayerInfoPaintable>>> { RTSPlayerGameInput::getRTSLayerInfoPaintable(self.as_RTSPlayerGameInput_mut()) }
    fn getMotionGestureInputList(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> { RTSPlayerGameInput::getMotionGestureInputList(self.as_RTSPlayerGameInput_mut()) }
    fn getGameCanvas(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>> { RTSPlayerGameInput::getGameCanvas(self.as_RTSPlayerGameInput_mut()) }
    fn isIsSingleKeyProcessing(&mut self) -> bool { RTSPlayerGameInput::isIsSingleKeyProcessing(self.as_RTSPlayerGameInput_mut()) }
    fn getScrollPlayerGameInput(&mut self) -> Option<Rc<RefCell<ScrollMapPlayerGameInput>>> { RTSPlayerGameInput::getScrollPlayerGameInput(self.as_RTSPlayerGameInput_mut()) }
}
impl RTSPlayerGameInputDyn for RTSPlayerGameInput {
    fn as_RTSPlayerGameInput(&self) -> &RTSPlayerGameInput { self }
    fn as_RTSPlayerGameInput_mut(&mut self) -> &mut RTSPlayerGameInput { self }
}

impl crate::org::allbinary::game::input::GameInput::GameInputDyn for RTSPlayerGameInput {
    fn as_GameInput(&self) -> &crate::org::allbinary::game::input::GameInput::GameInput { &self.base.base }
    fn as_GameInput_mut(&mut self) -> &mut crate::org::allbinary::game::input::GameInput::GameInput { &mut self.base.base }
}
impl crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn for RTSPlayerGameInput {
    fn as_PlayerGameInput(&self) -> &crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput { &self.base }
    fn as_PlayerGameInput_mut(&mut self) -> &mut crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput { &mut self.base }
}


