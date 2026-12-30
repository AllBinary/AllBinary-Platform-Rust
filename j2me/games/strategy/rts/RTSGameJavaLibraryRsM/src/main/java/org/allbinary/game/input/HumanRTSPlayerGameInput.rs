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
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInput;
use crate::org::allbinary::game::layer::MultiSelectPaintable::MultiSelectPaintable;
use crate::org::allbinary::game::layer::RTSGameStrings::RTSGameStrings;
use crate::org::allbinary::game::layer::RTSLayer::RTSLayer;
use crate::org::allbinary::game::layer::RTSLayerInfoPaintable::RTSLayerInfoPaintable;
use crate::org::allbinary::game::layer::RTSPlayerLayerInterface::RTSPlayerLayerInterface;
use crate::org::allbinary::game::state::GameStateFactory::GameStateFactory;
use crate::org::allbinary::input::motion::button::EndLevelNoBuildingSelectedTouchButtonsBuilder::EndLevelNoBuildingSelectedTouchButtonsBuilder;
use crate::org::allbinary::input::motion::button::EndLevelTouchButtonsBuilder::EndLevelTouchButtonsBuilder;
use crate::org::allbinary::input::motion::button::NoBuildingSelectedTouchButtonsBuilder::NoBuildingSelectedTouchButtonsBuilder;
use crate::org::allbinary::input::motion::button::RTSTouchButtonsBuilder::RTSTouchButtonsBuilder;
use crate::org::allbinary::media::audio::SelectBuildingSound::SelectBuildingSound;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::java::bool::BooleanFactory::BooleanFactory;
use crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvas;
use crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManager;
use crate::org::allbinary::game::layer::hud::event::GameNotificationEvent::GameNotificationEvent;
use crate::org::allbinary::game::layer::hud::event::GameNotificationEventHandler::GameNotificationEventHandler;
use crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayer;
use crate::org::allbinary::graphics::GPoint::GPoint;
use crate::org::allbinary::graphics::PointFactory::PointFactory;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionForm;
use crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem;
use crate::org::allbinary::graphics::paint::NullInitUpdatePaintable::NullInitUpdatePaintable;
use crate::org::allbinary::input::motion::button::TouchButtonsBuilderFactory::TouchButtonsBuilderFactory;
use crate::org::allbinary::input::motion::gesture::MotionGestureInput::MotionGestureInput;
use crate::org::allbinary::input::motion::gesture::TouchMotionGestureFactory::TouchMotionGestureFactory;
use crate::org::allbinary::input::motion::gesture::observer::BaseMotionGestureEventListener::BaseMotionGestureEventListener;
use crate::org::allbinary::input::motion::gesture::observer::BasicMotionGesturesHandler::BasicMotionGesturesHandler;
use crate::org::allbinary::input::motion::gesture::observer::MotionGestureEvent::MotionGestureEvent;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::logic::math::SmallIntegerSingletonFactory::SmallIntegerSingletonFactory;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::math::RectangleCollisionUtil::RectangleCollisionUtil;
use crate::org::allbinary::media::audio::ErrorSound::ErrorSound;
use crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPosition;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCompositeInterface::GeographicMapCompositeInterface;
use crate::org::allbinary::view::ViewPositionBase::ViewPositionBase;
use crate::java::lang::Exception::*;
use super::RTSPlayerGameInput::RTSPlayerGameInput;
use super::LayerPositionFinderInterface::LayerPositionFinderInterface;
use super::SelectRTSLayerVisitorFactoryInterface::SelectRTSLayerVisitorFactoryInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct HumanRTSPlayerGameInput {
    pub base: RTSPlayerGameInput,
    pub isDragging: bool,
    pub gameStateFactory: Option<Rc<RefCell<GameStateFactory>>>,
    pub rectangleCollisionUtil: Option<Rc<RefCell<RectangleCollisionUtil>>>,
    pub touchMotionGestureFactory: Option<Rc<RefCell<TouchMotionGestureFactory>>>,
    pub PRESSED: Option<Rc<RefCell<MotionGestureInput>>>,
    pub RELEASED: Option<Rc<RefCell<MotionGestureInput>>>,
    pub touchButtonsBuilderFactory: Option<Rc<RefCell<dyn crate::org::allbinary::input::motion::button::TouchButtonsBuilderFactory::TouchButtonsBuilderFactoryDyn>>>,
    pub notYoursGameNotificationEvent: Option<Rc<RefCell<GameNotificationEvent>>>,
    pub selectedRtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>>,
    pub startPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>,
    pub endPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>,
    pub POSSIBLE: String,
    pub AT: String,
    pub METHOD: String,
    pub ADDING: String,
    pub SPACE: String,
    pub multiSelectPaintable: Option<Rc<RefCell<MultiSelectPaintable>>>,
}

impl BaseMotionGestureEventListener for HumanRTSPlayerGameInput {
    fn onMotionGestureEvent(&mut self, mut motionGestureEvent: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::onMotionGestureEvent(self, motionGestureEvent) }
    fn onScrolledMotionGestureEvent(&mut self, mut motionGestureEvent: Option<Rc<RefCell<MotionGestureEvent>>>) { Self::onScrolledMotionGestureEvent(self, motionGestureEvent) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for HumanRTSPlayerGameInput {
    fn onEvent(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}
impl crate::org::allbinary::game::input::event::DownGameKeyEventListenerInterface::DownGameKeyEventListenerInterface for HumanRTSPlayerGameInput {
    fn onDownGameKeyEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onDownGameKeyEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}
impl crate::org::allbinary::game::input::event::GameKeyEventListenerInterface::GameKeyEventListenerInterface for HumanRTSPlayerGameInput {
}
impl crate::org::allbinary::game::input::event::PressGameKeyEventListenerInterface::PressGameKeyEventListenerInterface for HumanRTSPlayerGameInput {
    fn onPressGameKeyEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onPressGameKeyEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}
impl crate::org::allbinary::game::input::event::UpGameKeyEventListenerInterface::UpGameKeyEventListenerInterface for HumanRTSPlayerGameInput {
    fn onUpGameKeyEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onUpGameKeyEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}

impl HumanRTSPlayerGameInput {
    

    pub fn new_struct(mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>, mut inputList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut playerInputId: i32, mut towerInfoPaintable: Option<Rc<RefCell<RTSLayerInfoPaintable>>>, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerPositionFinderInterface: Option<Rc<RefCell<dyn LayerPositionFinderInterface>>>, mut selectRTSLayerVisitorFactoryInterface: Option<Rc<RefCell<dyn SelectRTSLayerVisitorFactoryInterface>>>, mut touchButtonsBuilderFactory: Option<Rc<RefCell<dyn crate::org::allbinary::input::motion::button::TouchButtonsBuilderFactory::TouchButtonsBuilderFactoryDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(gameCanvas, inputList, playerInputId, towerInfoPaintable, rtsPlayerLayerInterface, layerPositionFinderInterface, selectRTSLayerVisitorFactoryInterface, touchButtonsBuilderFactory);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>, mut inputList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut playerInputId: i32, mut towerInfoPaintable: Option<Rc<RefCell<RTSLayerInfoPaintable>>>, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerPositionFinderInterface: Option<Rc<RefCell<dyn LayerPositionFinderInterface>>>, mut selectRTSLayerVisitorFactoryInterface: Option<Rc<RefCell<dyn SelectRTSLayerVisitorFactoryInterface>>>, mut touchButtonsBuilderFactory: Option<Rc<RefCell<dyn crate::org::allbinary::input::motion::button::TouchButtonsBuilderFactory::TouchButtonsBuilderFactoryDyn>>>) {
        let this: &mut Self = self;
    this.base.init_struct(gameCanvas.clone(), inputList.clone(), playerInputId.clone(), towerInfoPaintable.clone(), rtsPlayerLayerInterface.clone(), layerPositionFinderInterface.clone(), selectRTSLayerVisitorFactoryInterface.clone());
        this.isDragging = false;
        this.gameStateFactory = GameStateFactory::getInstance();
        this.rectangleCollisionUtil = RectangleCollisionUtil::getInstance();
        this.touchMotionGestureFactory = TouchMotionGestureFactory::getInstance();
        this.PRESSED = ({ let java_field = jcall!(this.touchMotionGestureFactory).PRESSED.clone(); java_field }).clone();
        this.RELEASED = ({ let java_field = jcall!(this.touchMotionGestureFactory).RELEASED.clone(); java_field }).clone();
        this.selectedRtsLayer = CollidableDestroyableDamageableLayer::getNullInstance();
        this.startPoint = ({ let java_field = jcall!(PointFactory::getInstance()).ZERO_ZERO.clone(); java_field }).clone();
        this.endPoint = ({ let java_field = jcall!(PointFactory::getInstance()).ZERO_ZERO.clone(); java_field }).clone();
        this.POSSIBLE = String::from("Possible: ");
        this.AT = String::from("At: ");
        this.METHOD = String::from("makeSelection");
        this.ADDING = String::from("Adding: ");
        this.SPACE = ({ let java_field = jcall!(CommonSeps::getInstance()).SPACE.clone(); java_field }).clone();
        this.multiSelectPaintable = MultiSelectPaintable::new();
        // super(...) is in the struct literal above
        this.touchButtonsBuilderFactory = touchButtonsBuilderFactory.clone();
        let mut basicColorFactory: Option<Rc<RefCell<BasicColorFactory>>> = BasicColorFactory::getInstance();
        this.notYoursGameNotificationEvent = { let java_value = (GameNotificationEvent::new(crate::java::lang::JavaSelf::java_box_reference(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::input::HumanRTSPlayerGameInput::HumanRTSPlayerGameInput>(crate::java::lang::JavaSelf::java_self_address(&*this))), { let java_argument = ({ let java_field = jcall!(RTSGameStrings::getInstance()).NOT_YOURS.clone(); java_field }).clone(); java_argument }, { let java_argument = jcall!(SmallIntegerSingletonFactory::getInstance()).getAt(2); java_argument }, ({ let java_field = jcall!(basicColorFactory).PINK.clone(); java_field }).clone(), { let java_argument = ({ let java_field = jcall!(BooleanFactory::getInstance()).FALSE.clone(); java_field }).clone(); java_argument })).clone(); java_value };
        { let java_arguments = (crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this))),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::addListenerInterface(jcall!(BasicMotionGesturesHandler::getInstance()), java_arguments.0) };
    }

    pub fn new(mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>, mut inputList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut playerInputId: i32, mut towerInfoPaintable: Option<Rc<RefCell<RTSLayerInfoPaintable>>>, mut rtsPlayerLayerInterface: Option<Rc<RefCell<dyn RTSPlayerLayerInterface>>>, mut layerPositionFinderInterface: Option<Rc<RefCell<dyn LayerPositionFinderInterface>>>, mut selectRTSLayerVisitorFactoryInterface: Option<Rc<RefCell<dyn SelectRTSLayerVisitorFactoryInterface>>>, mut touchButtonsBuilderFactory: Option<Rc<RefCell<dyn crate::org::allbinary::input::motion::button::TouchButtonsBuilderFactory::TouchButtonsBuilderFactoryDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(gameCanvas, inputList, playerInputId, towerInfoPaintable, rtsPlayerLayerInterface, layerPositionFinderInterface, selectRTSLayerVisitorFactoryInterface, touchButtonsBuilderFactory);
        this
    }
    

    // throws Exception
    pub fn setAllBinaryGameLayerManager(&mut self, mut allBinaryGameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>) {
        let mut geographicMapCompositeInterface: Option<Rc<RefCell<dyn GeographicMapCompositeInterface>>> = { let reference = (allBinaryGameLayerManager).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn GeographicMapCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
        let mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>> = jcall!(geographicMapCompositeInterface).getGeographicMapInterface()[(0) as usize].clone();
        { let java_receiver = self.notYoursGameNotificationEvent.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getForegroundBasicColor(jcall!(geographicMapInterface)) }; java_argument },); jcall!(java_receiver).setBasicColorP(java_arguments.0); };
    }
    

    // throws Exception
    pub fn processDraggingMotionInput(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) -> bool {
        let mut motionGestureEvent: Option<Rc<RefCell<MotionGestureEvent>>> = { let java_object = ({ let java_arguments = (({ let java_value = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.getMotionGestureInputList())) }; java_value }) - 1,); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.getMotionGestureInputList()), java_arguments.0) }).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<MotionGestureEvent, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<MotionGestureEvent>>>>().expect("ClassCastException").clone() }) };
        let mut motionGestureInput: Option<Rc<RefCell<MotionGestureInput>>> = jcall!(motionGestureEvent).getMotionGesture();
        let mut rtsFormInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>>> = self.getSelectedRtsFormInput();
        if match (&motionGestureInput, &self.PRESSED) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            let mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = jcall!(motionGestureEvent).getCurrentPoint();
            if jcall!({ let receiver = jcall!(self.getRtsPlayerLayerInterface()).getCurrentScrollSelectionForm(); receiver }).isInForm(point.clone()) {
                self.isDragging = { let java_value = ({ let java_receiver = rtsFormInput.clone(); let java_arguments = ({ let java_argument = self.getSelectedRtsLayer(); java_argument }, { let java_argument = self.getRtsPlayerLayerInterface(); java_argument }, layerManager.clone(), point.clone(),); let java_result = jcall!(java_receiver).processSticky(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); java_result }).clone(); java_value };
            }
        } else if match (&motionGestureInput, &self.RELEASED) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            let mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = jcall!(motionGestureEvent).getCurrentPoint();
            if jcall!({ let receiver = jcall!(self.getRtsPlayerLayerInterface()).getCurrentScrollSelectionForm(); receiver }).isInForm(point.clone()) {
                { let java_receiver = rtsFormInput.clone(); let java_arguments = ({ let java_argument = self.getSelectedRtsLayer(); java_argument }, { let java_argument = self.getRtsPlayerLayerInterface(); java_argument }, layerManager.clone(), point.clone(),); jcall!(java_receiver).processAtPoint(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
            } else if jcall!(rtsFormInput).isStickyItemSelected() {
                let mut previousRtsFormInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>>> = rtsFormInput.clone();
                self.select(motionGestureEvent.clone());
                jcall!(self.getSelectedBuildingPlayerGameInput()).selectAllPreselected();
                { let java_receiver = previousRtsFormInput.clone(); let java_arguments = ({ let java_argument = self.getSelectedRtsLayer(); java_argument }, { let java_argument = self.getRtsPlayerLayerInterface(); java_argument }, layerManager.clone(), point.clone(),); jcall!(java_receiver).processAtPoint(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
                jcall!(self.getSelectedBuildingPlayerGameInput()).deselectAllPreselected();
            } else {
                self.select(motionGestureEvent.clone());
            }
            jcall!(rtsFormInput).setStickyItemSelected(false);
            { let java_receiver = rtsFormInput.clone(); let java_arguments = ({ let java_argument = ABCustomItem::getNullInstance(); java_argument },); jcall!(java_receiver).setSelectedStickyItem(java_arguments.0); };
            jcall!(rtsFormInput).setSelectedStickyItemIndex(-1);
            return true;
        }
        return false;
    }
    

    pub fn makeSelection(&mut self) {
        let mut rtsLayerList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = ({ let java_field = jcall!(jcall!(self.getRtsPlayerLayerInterface()).getPlayerOwnedRTSLayers()).as_PlayerOwnedRTSLayers_mut().rtsLayerList.clone(); java_field }).clone();
        let mut rectX1: i32 = jcall!(self.startPoint).getX();
        let mut rectY1: i32 = jcall!(self.startPoint).getY();
        let mut rectX2: i32 = jcall!(self.endPoint).getX();
        let mut rectY2: i32 = jcall!(self.endPoint).getY();
        if rectX1 > rectX2 {
            rectX2 = rectX1.clone();
            rectX1 = { let java_value = (jcall!(self.endPoint).getX()).clone(); java_value };
        }
        if rectY1 > rectY2 {
            rectY2 = rectY1.clone();
            rectY1 = { let java_value = (jcall!(self.endPoint).getY()).clone(); java_value };
        }
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(self.AT.clone());
        jcall!(stringBuffer).appendint(rectX1.clone());
        jcall!(stringBuffer).append(self.SPACE.clone());
        jcall!(stringBuffer).appendint(rectY1.clone());
        jcall!(stringBuffer).append(self.SPACE.clone());
        jcall!(stringBuffer).appendint(rectX2.clone());
        jcall!(stringBuffer).append(self.SPACE.clone());
        jcall!(stringBuffer).appendint(rectY2.clone());
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.METHOD.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        let mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>> = None;
        for index in (0..={ let java_bound = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(rtsLayerList)) } - 1; java_bound }).rev() {
            rtsLayer = { let java_value = ({ let erased = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(rtsLayerList), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::layer::RTSLayer::RTSLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>) }) }).clone(); java_value };
            { let java_receiver = stringBuffer.clone(); let java_arguments = (0, jcall!(stringBuffer).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
            let mut viewPosition: Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>> = jcall!(rtsLayer).getViewPosition();
            jcall!(stringBuffer).append(self.POSSIBLE.clone());
            { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::getName(jcall!(rtsLayer)) }; java_argument },); jcall!(java_receiver).append(java_arguments.0); };
            jcall!(stringBuffer).append(self.SPACE.clone());
            jcall!(stringBuffer).append(self.AT.clone());
            { let java_receiver = stringBuffer.clone(); let java_arguments = ((({ let java_value = jcall!(viewPosition).getX(); java_value }) + { let java_arguments = (); crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::getHalfWidth(jcall!(rtsLayer)) }).clone(),); jcall!(java_receiver).appendint(java_arguments.0); };
            jcall!(stringBuffer).append(self.SPACE.clone());
            { let java_receiver = stringBuffer.clone(); let java_arguments = ((({ let java_value = jcall!(viewPosition).getY(); java_value }) + { let java_arguments = (); crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::getHalfHeight(jcall!(rtsLayer)) }).clone(),); jcall!(java_receiver).appendint(java_arguments.0); };
            { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.METHOD.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            if { let java_receiver = self.rectangleCollisionUtil.clone(); let java_arguments = (rectX1.clone(), rectY1.clone(), rectX2.clone(), rectY2.clone(), { let java_argument = ({ let java_value = jcall!(viewPosition).getX(); java_value }) + { let java_arguments = (); crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::getHalfWidth(jcall!(rtsLayer)) }; java_argument }, ({ let java_value = jcall!(viewPosition).getY(); java_value }) + { let java_arguments = (); crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::getHalfHeight(jcall!(rtsLayer)) },); let java_result = jcall!(java_receiver).isInside(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4, java_arguments.5); java_result } {
                { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(self.ADDING.clone()).append({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::getName(jcall!(rtsLayer)) }; java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), self.METHOD.clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
                jcall!(rtsLayer).select();
                jcall!(self.getSelectedBuildingPlayerGameInput()).addSelectedRTSLayer(rtsLayer.clone());
            }
        }
        let mut gameLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>> = jcall!(self.getSelectedBuildingPlayerGameInput()).getLastSelectedRtsLayer();
        if !match (&gameLayer, &CollidableDestroyableDamageableLayer::getNullInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            let mut lastRTSLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>> = (gameLayer).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
            if !match (&jcall!(lastRTSLayer).getScrollSelectionForm(), &ScrollSelectionForm::getNullScrollSelectionForm()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                { let java_arguments = ({ let java_argument = jcall!(lastRTSLayer).getScrollSelectionForm(); java_argument }, { let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn::getRTSFormInput(jcall!(lastRTSLayer)) }; java_argument },); self.updateForm(java_arguments.0, java_arguments.1) };
                self.setSelectedRtsLayer(lastRTSLayer.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>));
            }
        }
        self.updatePaintable();
    }
    

    // throws Exception
    pub fn processSelectionBoxMotionInput(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        for index in (0..={ let java_bound = ({ let java_value = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.getMotionGestureInputList())) }; java_value }) - 1; java_bound }).rev() {
            let mut motionGestureEvent: Option<Rc<RefCell<MotionGestureEvent>>> = { let java_object = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.getMotionGestureInputList()), java_arguments.0) }).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<MotionGestureEvent, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<MotionGestureEvent>>>>().expect("ClassCastException").clone() }) };
            let mut motionGestureInput: Option<Rc<RefCell<MotionGestureInput>>> = jcall!(motionGestureEvent).getMotionGesture();
            let mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = jcall!(motionGestureEvent).getCurrentPoint();
            if match (&motionGestureInput, &({ let java_field = jcall!(self.touchMotionGestureFactory).PRESSED.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                self.startPoint = point.clone();
                self.endPoint = point.clone();
            } else if match (&motionGestureInput, &({ let java_field = jcall!(self.touchMotionGestureFactory).RELEASED.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                self.endPoint = point.clone();
                self.makeSelection();
                self.startPoint = { let java_value = (({ let java_field = jcall!(PointFactory::getInstance()).ZERO_ZERO.clone(); java_field })).clone(); java_value }.clone();
                self.endPoint = { let java_value = (({ let java_field = jcall!(PointFactory::getInstance()).ZERO_ZERO.clone(); java_field })).clone(); java_value }.clone();
            } else {
                self.endPoint = point.clone();
            }
        }
    }
    

    // throws Exception
    pub fn processMotionInput(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        if ({ let java_value = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.getMotionGestureInputList())) }; java_value }) > 0 {
            let mut endDrag: bool = self.processDraggingMotionInput(layerManager.clone());
            if !self.isDragging {
                self.processSelectionBoxMotionInput(layerManager.clone());
            }
            if endDrag {
                self.isDragging = false;
            }
        }
        { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(self.getMotionGestureInputList())) };
    }
    

    pub fn setSelectedRtsFormInput(&mut self, mut selectedRtsFormInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>>>) {
        let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
        { let java_receiver = self.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(CommonLabels::getInstance()).START.clone(); java_field }).clone()).append({ let java_argument = jcall!(StringUtil::getInstance()).toString(crate::java::lang::JavaSelf::java_box_reference(selectedRtsFormInput.clone())); java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setSelectedRtsFormInput"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        { let java_arguments = (selectedRtsFormInput.clone(),); self.base.setSelectedRtsFormInput(java_arguments.0) };
        { let java_arguments = ({ let java_argument = CollidableDestroyableDamageableLayer::getNullInstance(); java_argument },); self.setSelectedRtsLayer(java_arguments.0) };
    }
    

    pub fn updateFormForLayer(&mut self, mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>) {
        let mut scrollSelectionForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>> = jcall!(rtsLayer).getScrollSelectionForm();
        if ({ let java_value = !match (&scrollSelectionForm, &ScrollSelectionForm::getNullScrollSelectionForm()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false }; java_value }) && match (&jcall!(self.getRtsPlayerLayerInterface()).getGroupInterface()[(0) as usize], &{ let java_arguments = (); crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::getGroupInterface(jcall!(rtsLayer)) }[(0) as usize]) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_arguments = (scrollSelectionForm.clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn::getRTSFormInput(jcall!(rtsLayer)) }; java_argument },); self.updateForm(java_arguments.0, java_arguments.1) };
            jcall!(self.getSelectedBuildingPlayerGameInput()).setSelectedRTSLayer({ let java_argument = CollidableDestroyableDamageableLayer::getNullInstance(); java_argument });
            self.setSelectedRtsLayer(rtsLayer.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>));
        } else {
            jcall!(self.getRtsPlayerLayerInterface()).setCurrentScrollSelectionForm({ let java_argument = jcall!(self.getRtsPlayerLayerInterface()).getBuildingScrollSelectionForm(); java_argument });
            { let java_arguments = ({ let java_argument = jcall!(self.getRtsPlayerLayerInterface()).getRTSFormInput(); java_argument },); self.setSelectedRtsFormInput(java_arguments.0) };
            jcall!(self.getSelectedBuildingPlayerGameInput()).setSelectedRTSLayer({ let java_argument = CollidableDestroyableDamageableLayer::getNullInstance(); java_argument });
        }
    }
    

    pub fn updateForm(&mut self, mut scrollSelectionForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>>, mut rtfFormInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>>>) {
        jcall!(self.getRtsPlayerLayerInterface()).setCurrentScrollSelectionForm(scrollSelectionForm.clone());
        self.setSelectedRtsFormInput(rtfFormInput.clone());
    }
    

    // throws Exception
    pub fn setSelectedRTSLayer(&mut self, mut rtSLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>>, mut geographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) {
        if ({ let java_value = !match (&rtSLayer, &CollidableDestroyableDamageableLayer::getNullInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false }; java_value }) && !match (&jcall!(self.getRtsPlayerLayerInterface()).getGroupInterface()[(0) as usize], &{ let java_arguments = (); crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::getGroupInterface(jcall!(rtSLayer)) }[(0) as usize]) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            jcall!(self.getRtsPlayerLayerInterface()).add({ let java_argument = ErrorSound::getInstance(); java_argument });
            { let java_arguments = (self.notYoursGameNotificationEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(GameNotificationEventHandler::getInstance()), java_arguments.0) };
            return;
        }
        let mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>> = self.getGameCanvas();
        if !match (&rtSLayer, &CollidableDestroyableDamageableLayer::getNullInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            jcall!(self.getRtsPlayerLayerInterface()).add({ let java_argument = SelectBuildingSound::getInstance(); java_argument });
            let mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>> = (rtSLayer).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
            jcall!(rtsLayer).select();
            self.updateFormForLayer(rtsLayer.clone());
            if match (&{ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getGameState(jcall!(gameCanvas)) }, &({ let java_field = jcall!(self.gameStateFactory).PLAYING_GAME_STATE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                if { let java_arguments = (); crate::org::allbinary::game::layer::RTSInterface::RTSInterface::isSelfUpgradeable(jcall!(rtsLayer)) } {
                    jcall!(gameCanvas).updateCurrentTouchInputFactory(RTSTouchButtonsBuilder::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>));
                } else {
                    jcall!(gameCanvas).updateCurrentTouchInputFactory(NoBuildingSelectedTouchButtonsBuilder::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>));
                }
            } else {
                let mut endLevelTouchButtonsBuilder: Option<Rc<RefCell<EndLevelTouchButtonsBuilder>>> = EndLevelTouchButtonsBuilder::new();
                if !crate::java::lang::JavaSelf::java_is_null(&(self.touchButtonsBuilderFactory)) {
                    { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::input::motion::button::TouchButtonsBuilderFactory::TouchButtonsBuilderFactoryDyn::getInstance(jcall!(self.touchButtonsBuilderFactory)) }; java_argument },); crate::org::allbinary::input::motion::button::TouchButtonsListBuilder::TouchButtonsListBuilderDyn::add(jcall!(endLevelTouchButtonsBuilder), java_arguments.0) };
                }
                jcall!(gameCanvas).updateCurrentTouchInputFactory(endLevelTouchButtonsBuilder.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>));
            }
        } else {
            jcall!(self.logUtil).putF(String::from("Set Player Default Form"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("setSelectedRTSLayer"));
            jcall!(self.getRtsPlayerLayerInterface()).setCurrentScrollSelectionForm({ let java_argument = jcall!(self.getRtsPlayerLayerInterface()).getBuildingScrollSelectionForm(); java_argument });
            { let java_arguments = ({ let java_argument = jcall!(self.getRtsPlayerLayerInterface()).getRTSFormInput(); java_argument },); self.setSelectedRtsFormInput(java_arguments.0) };
            jcall!(self.getSelectedBuildingPlayerGameInput()).setSelectedRTSLayer({ let java_argument = CollidableDestroyableDamageableLayer::getNullInstance(); java_argument });
            if match (&{ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getGameState(jcall!(gameCanvas)) }, &({ let java_field = jcall!(self.gameStateFactory).PLAYING_GAME_STATE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                jcall!(gameCanvas).updateCurrentTouchInputFactory(NoBuildingSelectedTouchButtonsBuilder::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>));
            } else {
                let mut endLevelNoBuildingSelectedTouchButtonsBuilder: Option<Rc<RefCell<EndLevelNoBuildingSelectedTouchButtonsBuilder>>> = EndLevelNoBuildingSelectedTouchButtonsBuilder::new();
                if !crate::java::lang::JavaSelf::java_is_null(&(self.touchButtonsBuilderFactory)) {
                    { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::input::motion::button::TouchButtonsBuilderFactory::TouchButtonsBuilderFactoryDyn::getInstance(jcall!(self.touchButtonsBuilderFactory)) }; java_argument },); crate::org::allbinary::input::motion::button::TouchButtonsListBuilder::TouchButtonsListBuilderDyn::add(jcall!(endLevelNoBuildingSelectedTouchButtonsBuilder), java_arguments.0) };
                }
                jcall!(gameCanvas).updateCurrentTouchInputFactory(endLevelNoBuildingSelectedTouchButtonsBuilder.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>));
            }
        }
        jcall!(self.getSelectedRtsFormInput()).setSelectedGeographicCellPosition(geographicMapCellPosition.clone());
        jcall!(self.getSelectedBuildingPlayerGameInput()).setSelectedRTSLayer(rtSLayer.clone());
        self.updatePaintable();
    }
    

    pub fn updatePaintable(&mut self) {
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = jcall!(self.getSelectedBuildingPlayerGameInput()).getSelectedBasicArrayList();
        if { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(list)) } > 1 {
            let mut geographicMapCompositeInterface: Option<Rc<RefCell<dyn GeographicMapCompositeInterface>>> = { let reference = (self.getGameCanvas()).clone(); reference.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<dyn GeographicMapCompositeInterface, _>(&reference).expect("ClassCastException: unregistered Java interface")) };
            let mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>> = jcall!(geographicMapCompositeInterface).getGeographicMapInterface()[(0) as usize].clone();
            { let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getForegroundBasicColor(jcall!(geographicMapInterface)) }; java_argument },); crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::setBasicColorP(jcall!(self.multiSelectPaintable), java_arguments.0) };
            jcall!(self.multiSelectPaintable).update(list.clone());
            jcall!(self.getRTSLayerInfoPaintable()).updateRTSLayerInfoSelection(self.multiSelectPaintable.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn>>));
        } else if { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(list)) } == 1 {
            let mut rtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>> = { let erased = ({ let java_arguments = (0,); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(list), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::game::layer::RTSLayer::RTSLayer>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::layer::RTSLayer::RTSLayerDyn>>) }) };
            jcall!(self.getRTSLayerInfoPaintable()).updateRTSLayerInfoSelection(jcall!(rtsLayer).createHudPaintable());
        } else {
            jcall!(self.getRTSLayerInfoPaintable()).updateRTSLayerInfoInit({ let java_argument = NullInitUpdatePaintable::getInstance(); java_argument });
        }
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { let java_arguments = (graphics.clone(),); self.base.paint(java_arguments.0) };
        if ({ let java_value = !match (&self.startPoint, &({ let java_field = jcall!(PointFactory::getInstance()).ZERO_ZERO.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false }; java_value }) && !match (&self.endPoint, &({ let java_field = jcall!(PointFactory::getInstance()).ZERO_ZERO.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            { let java_receiver = graphics.clone(); let java_arguments = (jcall!(({ let java_field = jcall!(BasicColorFactory::getInstance()).RED.clone(); java_field })).intValue(),); jcall!(java_receiver).setColor(java_arguments.0); };
            let mut rectX1: i32 = jcall!(self.startPoint).getX();
            let mut rectY1: i32 = jcall!(self.startPoint).getY();
            let mut rectX2: i32 = jcall!(self.endPoint).getX();
            let mut rectY2: i32 = jcall!(self.endPoint).getY();
            if rectX1 > rectX2 {
                rectX2 = rectX1.clone();
                rectX1 = { let java_value = (jcall!(self.endPoint).getX()).clone(); java_value };
            }
            if rectY1 > rectY2 {
                rectY2 = rectY1.clone();
                rectY1 = { let java_value = (jcall!(self.endPoint).getY()).clone(); java_value };
            }
            jcall!(graphics).drawRect(rectX1.clone(), rectY1.clone(), rectX2 - rectX1, rectY2 - rectY1);
        }
    }
    

    pub fn onMotionGestureEvent(&mut self, mut motionGestureEvent: Option<Rc<RefCell<MotionGestureEvent>>>) {
        { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(motionGestureEvent.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(self.getMotionGestureInputList()), java_arguments.0) };
    }
    

    pub fn onScrolledMotionGestureEvent(&mut self, mut motionGestureEvent: Option<Rc<RefCell<MotionGestureEvent>>>) {
    }
    

    pub fn getSelectedRtsLayer(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>> {
        return self.selectedRtsLayer.clone();
    }
    

    pub fn setSelectedRtsLayer(&mut self, mut selectedRtsLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>>) {
        self.selectedRtsLayer = selectedRtsLayer.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn BaseMotionGestureEventListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn BaseMotionGestureEventListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::DownGameKeyEventListenerInterface::DownGameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::DownGameKeyEventListenerInterface::DownGameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::GameKeyEventListenerInterface::GameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::GameKeyEventListenerInterface::GameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::PressGameKeyEventListenerInterface::PressGameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::PressGameKeyEventListenerInterface::PressGameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::UpGameKeyEventListenerInterface::UpGameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::UpGameKeyEventListenerInterface::UpGameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::input::motion::gesture::observer::BaseMotionGestureEventListener::BaseMotionGestureEventListener>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " HumanRTSPlayerGameInput RTSPlayerGameInput PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " HumanRTSPlayerGameInput RTSPlayerGameInput PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " HumanRTSPlayerGameInput RTSPlayerGameInput PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " HumanRTSPlayerGameInput RTSPlayerGameInput PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: RTSPlayerGameInput::default_struct(),
            isDragging: false,
            gameStateFactory: None,
            rectangleCollisionUtil: None,
            touchMotionGestureFactory: None,
            PRESSED: None,
            RELEASED: None,
            touchButtonsBuilderFactory: None,
            notYoursGameNotificationEvent: None,
            selectedRtsLayer: None,
            startPoint: None,
            endPoint: None,
            POSSIBLE: String::new(),
            AT: String::new(),
            METHOD: String::new(),
            ADDING: String::new(),
            SPACE: String::new(),
            multiSelectPaintable: None,
        }
    }
}
impl std::ops::Deref for HumanRTSPlayerGameInput {
    type Target = RTSPlayerGameInput;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for HumanRTSPlayerGameInput {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInputDyn for HumanRTSPlayerGameInput {
    fn as_RTSPlayerGameInput(&self) -> &crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInput { &self.base }
    fn as_RTSPlayerGameInput_mut(&mut self) -> &mut crate::org::allbinary::game::input::RTSPlayerGameInput::RTSPlayerGameInput { &mut self.base }
    fn setAllBinaryGameLayerManager(&mut self, mut allBinaryGameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>) { Self::setAllBinaryGameLayerManager(self, allBinaryGameLayerManager) }
    fn processMotionInput(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processMotionInput(self, layerManager) }
    fn setSelectedRTSLayer(&mut self, mut rtSLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::special::CollidableDestroyableDamageableLayer::CollidableDestroyableDamageableLayerDyn>>>, mut geographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) { Self::setSelectedRTSLayer(self, rtSLayer, geographicMapCellPosition) }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn updatePaintable(&mut self) { Self::updatePaintable(self) }
    fn setSelectedRtsFormInput(&mut self, mut selectedRtsFormInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::form::RTSFormInput::RTSFormInputDyn>>>) { Self::setSelectedRtsFormInput(self, selectedRtsFormInput) }
}
impl crate::org::allbinary::game::input::GameInput::GameInputDyn for HumanRTSPlayerGameInput {
    fn as_GameInput(&self) -> &crate::org::allbinary::game::input::GameInput::GameInput { &self.base.base.base }
    fn as_GameInput_mut(&mut self) -> &mut crate::org::allbinary::game::input::GameInput::GameInput { &mut self.base.base.base }
}
impl crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn for HumanRTSPlayerGameInput {
    fn as_PlayerGameInput(&self) -> &crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput { &self.base.base }
    fn as_PlayerGameInput_mut(&mut self) -> &mut crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput { &mut self.base.base }
}


