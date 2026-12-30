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
// package org.allbinary.game.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::animation::Animation::Animation;
use crate::org::allbinary::animation::NullAnimationFactory::NullAnimationFactory;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::color::BasicColorFactory::BasicColorFactory;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessor;
use crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface;
use crate::org::allbinary::graphics::font::UpdateMyFontProcessor::UpdateMyFontProcessor;
use crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintable;
use crate::org::allbinary::input::motion::button::CommonButtons::CommonButtons;
use crate::org::allbinary::input::motion::button::TouchButtonLocationHelper::TouchButtonLocationHelper;
use crate::org::allbinary::logic::math::PrimitiveLongUtil::PrimitiveLongUtil;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct SelectionHudPaintable {
    pub base: InitUpdatePaintable,
    pub y: i32,
    pub primitiveLongUtil: Option<Rc<RefCell<PrimitiveLongUtil>>>,
    pub updateMyFontProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>>,
    pub myFontProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>>,
    pub x: i32,
    pub textX: i32,
    pub imageX: i32,
    pub basicColor: Option<Rc<RefCell<BasicColor>>>,
    pub color: i32,
    pub width: i32,
    pub height: i32,
    pub name: String,
    pub animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>,
    pub backgroundColor: i32,
}

impl UpdateMyFontInterface for SelectionHudPaintable {
    fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::updateMeasurement(self, graphics) }
}
impl crate::org::allbinary::graphics::paint::InitUpdatePaintableInterface::InitUpdatePaintableInterface for SelectionHudPaintable {
}
impl crate::org::allbinary::init::InitInterface::InitInterface for SelectionHudPaintable {
    fn init(&mut self) { crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintable::init(crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn::as_InitUpdatePaintable_mut(self)) }
}
impl crate::org::allbinary::init::UpdateInterface::UpdateInterface for SelectionHudPaintable {
    fn update(&mut self) { Self::update(self) }
}

impl SelectionHudPaintable {
    

    pub fn new_struct() -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct();
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self) {
        let this: &mut Self = self;
    this.base = InitUpdatePaintable::new_struct();
        this.y = ({ let java_field = jcall!(CommonButtons::getInstance()).STANDARD_BUTTON_SIZE.clone(); java_field }) + 17;
        this.updateMyFontProcessor = UpdateMyFontProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this)))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>);
        this.myFontProcessor = this.updateMyFontProcessor.clone();
        this.basicColor = ({ let java_field = jcall!(BasicColorFactory::getInstance()).BLACK.clone(); java_field }).clone();
        this.name = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        this.animationInterface = jcall!(NullAnimationFactory::getFactoryInstance()).getInstance(0);
        this.backgroundColor = jcall!(({ let java_field = jcall!(BasicColorFactory::getInstance()).GREY.clone(); java_field })).intValue();
        { let java_arguments = (); crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn::update(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) };
        this.primitiveLongUtil = { let java_value = (PrimitiveLongUtil::createPowerOfTen(10000)).clone(); java_value };
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct();
        this
    }
    

    pub fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        let mut commonButtons: Option<Rc<RefCell<CommonButtons>>> = CommonButtons::getInstance();
        let mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>> = { let java_arguments = (); crate::javax::microedition::lcdui::Graphics::GraphicsDyn::getFont(jcall!(graphics)) };
        { let java_arguments = (({ let java_field = jcall!(commonButtons).STANDARD_BUTTON_SIZE.clone(); java_field }) + crate::javax::microedition::lcdui::Font::Font::getHeightOnReference((font).clone()),); crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn::setHeight(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        self.myFontProcessor = { let java_value = (MyFontProcessor::getInstance()).clone(); java_value };
    }
    

    pub fn update(&mut self) {
        let mut commonButtons: Option<Rc<RefCell<CommonButtons>>> = CommonButtons::getInstance();
        let mut touchButtonLocationHelper: Option<Rc<RefCell<TouchButtonLocationHelper>>> = TouchButtonLocationHelper::new();
        let mut displayInfoSingleton: Option<Rc<RefCell<DisplayInfoSingleton>>> = DisplayInfoSingleton::getInstance();
        self.x = { let java_value = (({ let java_field = jcall!(commonButtons).STANDARD_BUTTON_SIZE.clone(); java_field }) + jcall!(touchButtonLocationHelper).getColumnsRemainderHalf()).clone(); java_value };
        self.textX = { let java_arguments = (); crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn::getX(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } + 4;
        self.width = { let java_value = (({ let java_value = jcall!(displayInfoSingleton).getLastWidth(); java_value }) - { let java_arguments = (); crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn::getX(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } * 2).clone(); java_value };
        self.imageX = { let java_value = (({ let java_value = { let java_arguments = (); crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn::getWidth(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_value }) + ({ let java_value = jcall!(touchButtonLocationHelper).getColumnsRemainderHalf(); java_value }) - 10).clone(); java_value };
        self.myFontProcessor = self.updateMyFontProcessor.clone();
    }
    

    pub fn updateSelectionInfo(&mut self) {
    }
    

    pub fn updateInfo(&mut self) {
    }
    

    pub fn getPrimitiveLongUtil(&mut self) -> Option<Rc<RefCell<PrimitiveLongUtil>>> {
        return self.primitiveLongUtil.clone();
    }
    

    pub fn setAnimationInterface(&mut self, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>) {
        self.animationInterface = animationInterface.clone();
    }
    

    pub fn getAnimationInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> {
        return self.animationInterface.clone();
    }
    

    pub fn setName(&mut self, mut name: String) {
        self.name = name.clone();
    }
    

    pub fn getName(&mut self) -> String {
        return self.name.clone();
    }
    

    pub fn setBasicColorP(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        self.basicColor = basicColor.clone();
        { let java_arguments = (jcall!(basicColor).intValue(),); crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn::setColor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn getBasicColorP(&mut self) -> Option<Rc<RefCell<BasicColor>>> {
        return self.basicColor.clone();
    }
    

    pub fn setColor(&mut self, mut color: i32) {
        self.color = color.clone();
    }
    

    pub fn getColor(&mut self) -> i32 {
        return self.color.clone();
    }
    

    pub fn getWidth(&mut self) -> i32 {
        return self.width.clone();
    }
    

    pub fn setHeight(&mut self, mut height: i32) {
        self.height = height.clone();
    }
    

    pub fn getHeight(&mut self) -> i32 {
        return self.height.clone();
    }
    

    pub fn getX(&mut self) -> i32 {
        return self.x.clone();
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { if matches!((&self.myFontProcessor,&self.updateMyFontProcessor),(Some(current),Some(update)) if std::ptr::addr_eq(Rc::as_ptr(current),Rc::as_ptr(update))) { crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface::updateMeasurement(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self)), self), graphics.clone()); } else { jcall!(self.myFontProcessor).process(graphics.clone()); } };
        jcall!(graphics).setColor(self.backgroundColor.clone());
        { let java_receiver = graphics.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn::getX(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, self.y.clone(), { let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn::getWidth(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, { let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn::getHeight(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).drawRect(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
        { let java_receiver = graphics.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn::getColor(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).setColor(java_arguments.0); };
        { let java_receiver = graphics.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn::getName(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument }, self.textX.clone(), self.y.clone(), 0,); jcall!(java_receiver).drawString(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3); };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::InitUpdatePaintableInterface::InitUpdatePaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::InitUpdatePaintableInterface::InitUpdatePaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::init::InitInterface::InitInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::init::InitInterface::InitInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::init::UpdateInterface::UpdateInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::init::UpdateInterface::UpdateInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " SelectionHudPaintable InitUpdatePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::layer::SelectionHudPaintable::SelectionHudPaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " SelectionHudPaintable InitUpdatePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " SelectionHudPaintable InitUpdatePaintable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: InitUpdatePaintable::new_struct(),
            y: 0,
            primitiveLongUtil: None,
            updateMyFontProcessor: None,
            myFontProcessor: None,
            x: 0,
            textX: 0,
            imageX: 0,
            basicColor: None,
            color: 0,
            width: 0,
            height: 0,
            name: String::new(),
            animationInterface: None,
            backgroundColor: 0,
        }
    }
}
impl std::ops::Deref for SelectionHudPaintable {
    type Target = InitUpdatePaintable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for SelectionHudPaintable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait SelectionHudPaintableDyn: crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn + crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface {
    fn as_SelectionHudPaintable(&self) -> &SelectionHudPaintable;
    fn as_SelectionHudPaintable_mut(&mut self) -> &mut SelectionHudPaintable;
    fn updateSelectionInfo(&mut self) { SelectionHudPaintable::updateSelectionInfo(self.as_SelectionHudPaintable_mut()) }
    fn updateInfo(&mut self) { SelectionHudPaintable::updateInfo(self.as_SelectionHudPaintable_mut()) }
    fn getPrimitiveLongUtil(&mut self) -> Option<Rc<RefCell<PrimitiveLongUtil>>> { SelectionHudPaintable::getPrimitiveLongUtil(self.as_SelectionHudPaintable_mut()) }
    fn setAnimationInterface(&mut self, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>) { SelectionHudPaintable::setAnimationInterface(self.as_SelectionHudPaintable_mut(), animationInterface) }
    fn getAnimationInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>> { SelectionHudPaintable::getAnimationInterface(self.as_SelectionHudPaintable_mut()) }
    fn setName(&mut self, mut name: String) { SelectionHudPaintable::setName(self.as_SelectionHudPaintable_mut(), name) }
    fn getName(&mut self) -> String { SelectionHudPaintable::getName(self.as_SelectionHudPaintable_mut()) }
    fn getBasicColorP(&mut self) -> Option<Rc<RefCell<BasicColor>>> { SelectionHudPaintable::getBasicColorP(self.as_SelectionHudPaintable_mut()) }
    fn setColor(&mut self, mut color: i32) { SelectionHudPaintable::setColor(self.as_SelectionHudPaintable_mut(), color) }
    fn getColor(&mut self) -> i32 { SelectionHudPaintable::getColor(self.as_SelectionHudPaintable_mut()) }
    fn getWidth(&mut self) -> i32 { SelectionHudPaintable::getWidth(self.as_SelectionHudPaintable_mut()) }
    fn setHeight(&mut self, mut height: i32) { SelectionHudPaintable::setHeight(self.as_SelectionHudPaintable_mut(), height) }
    fn getHeight(&mut self) -> i32 { SelectionHudPaintable::getHeight(self.as_SelectionHudPaintable_mut()) }
    fn getX(&mut self) -> i32 { SelectionHudPaintable::getX(self.as_SelectionHudPaintable_mut()) }
}
impl SelectionHudPaintableDyn for SelectionHudPaintable {
    fn as_SelectionHudPaintable(&self) -> &SelectionHudPaintable { self }
    fn as_SelectionHudPaintable_mut(&mut self) -> &mut SelectionHudPaintable { self }
}

impl crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintableDyn for SelectionHudPaintable {
    fn as_InitUpdatePaintable(&self) -> &crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintable { &self.base }
    fn as_InitUpdatePaintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::InitUpdatePaintable::InitUpdatePaintable { &mut self.base }
    fn update(&mut self) { Self::update(self) }
}
impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for SelectionHudPaintable {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base.base }
    fn setBasicColorP(&mut self, mut basicColor: Option<Rc<RefCell<BasicColor>>>) { Self::setBasicColorP(self, basicColor) }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for SelectionHudPaintable {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::paint::Paintable::Paintable::paintThreed(crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::as_Paintable_mut(self), p1) }
}


