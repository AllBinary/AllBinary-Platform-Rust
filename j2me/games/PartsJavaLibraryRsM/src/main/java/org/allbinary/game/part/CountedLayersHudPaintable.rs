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
// package org.allbinary.game.part
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Font::Font;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::game::layer::pickup::PickedUpLayerInterfaceFactoryInterface::PickedUpLayerInterfaceFactoryInterface;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessor;
use crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface;
use crate::org::allbinary::graphics::font::UpdateMyFontProcessor::UpdateMyFontProcessor;
use crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use super::PartInterface::PartInterface;
use super::CountedLayerInterfaceFactoryPart::CountedLayerInterfaceFactoryPart;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CountedLayersHudPaintable {
    pub displayInfoSingleton: Option<Rc<RefCell<DisplayInfoSingleton>>>,
    pub partInterfaceArray: Vec<Option<Rc<RefCell<dyn PartInterface>>>>,
    pub countedTotalStringColor: i32,
    pub countedPartsBorder: i32,
    pub startIndex: i32,
    pub dropSize: i32,
    pub myFontProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>>,
    pub height: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CountedLayersHudPaintable
impl crate::java::lang::JavaCycles::JavaTrace for CountedLayersHudPaintable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.displayInfoSingleton, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.partInterfaceArray, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.myFontProcessor, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.displayInfoSingleton);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.partInterfaceArray);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.myFontProcessor);
    }
}

pub static mut CountedLayersHudPaintable_XXStringWidth: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
impl PaintableInterface for CountedLayersHudPaintable {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paintThreed(self, graphics) }
}
impl UpdateMyFontInterface for CountedLayersHudPaintable {
    fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::updateMeasurement(self, graphics) }
}

impl CountedLayersHudPaintable {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut partInterfaceArray: Vec<Option<Rc<RefCell<dyn PartInterface>>>>, mut dropSize: i32, mut startIndex: i32, mut countedTotalStringColor: i32, mut countedPartsBorder: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(partInterfaceArray, dropSize, startIndex, countedTotalStringColor, countedPartsBorder);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut partInterfaceArray: Vec<Option<Rc<RefCell<dyn PartInterface>>>>, mut dropSize: i32, mut startIndex: i32, mut countedTotalStringColor: i32, mut countedPartsBorder: i32) {
        let this: &mut Self = self;
        this.displayInfoSingleton = DisplayInfoSingleton::getInstance();
        this.myFontProcessor = UpdateMyFontProcessor::new(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this)))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::font::MyFontProcessor::MyFontProcessorDyn>>);
        this.partInterfaceArray = partInterfaceArray.clone();
        this.startIndex = startIndex.clone();
        this.countedTotalStringColor = countedTotalStringColor.clone();
        this.countedPartsBorder = countedPartsBorder.clone();
        this.dropSize = dropSize.clone();
    }

    pub fn new(mut partInterfaceArray: Vec<Option<Rc<RefCell<dyn PartInterface>>>>, mut dropSize: i32, mut startIndex: i32, mut countedTotalStringColor: i32, mut countedPartsBorder: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(partInterfaceArray, dropSize, startIndex, countedTotalStringColor, countedPartsBorder);
        this
    }
    

    pub fn updateMeasurement(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        let mut font: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Font::FontDyn>>> = jcall!(graphics).getFont();
        self.height = { let java_value = (crate::javax::microedition::lcdui::Font::Font::getHeightOnReference((font).clone())).clone(); java_value };
        if self.dropSize > crate::javax::microedition::lcdui::Font::Font::getHeightOnReference((font).clone()) {
            self.height = self.dropSize.clone();
        }
        if unsafe { CountedLayersHudPaintable_XXStringWidth.clone() } == 0 {
            let mut XXString: String = String::from("XX");
            unsafe { *CountedLayersHudPaintable_XXStringWidth = crate::javax::microedition::lcdui::Font::Font::stringWidthOnReference((font).clone(), XXString.clone()) };
        }
        self.myFontProcessor = { let java_value = (MyFontProcessor::getInstance()).clone(); java_value };
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { if self.myFontProcessor.as_ref().is_some_and(|current| { let processor = current.borrow(); let any: &dyn std::any::Any = &*processor; any.downcast_ref::<crate::org::allbinary::graphics::font::UpdateMyFontProcessor::UpdateMyFontProcessor>().and_then(|p| p.updateMeasurementProcessor.as_ref()).is_some_and(|target| crate::java::lang::JavaSelf::java_self_object_address(target.as_ptr() as *const () as usize) == crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*self))) }) { self.updateMeasurement(graphics.clone()); } else { jcall!(self.myFontProcessor).process(graphics.clone()); } };
        let mut lastWidth: i32 = jcall!(self.displayInfoSingleton).getLastWidth();
        let mut widthEdge: i32 = lastWidth - self.dropSize;
        let mut size: i32 = (self.partInterfaceArray.len() as i32).clone();
        let mut count: i32 = 0;
        let mut y: i32 = 0;
        let mut countedLayerInterfaceFactory: Option<Rc<RefCell<CountedLayerInterfaceFactoryPart>>> = None;
        let mut pickedUpLayerInterfaceFactoryInterface: Option<Rc<RefCell<dyn PickedUpLayerInterfaceFactoryInterface>>> = None;
        let mut layerInterface: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>> = None;
        let mut charArray: Vec<char> = Vec::new();
        for index in (self.startIndex..size) {
            countedLayerInterfaceFactory = (self.partInterfaceArray[(index) as usize]).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<CountedLayerInterfaceFactoryPart>() }, "ClassCastException: not a CountedLayerInterfaceFactoryPart"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<CountedLayerInterfaceFactoryPart>) } });
            if jcall!(countedLayerInterfaceFactory).getTotal() > 0 {
                pickedUpLayerInterfaceFactoryInterface = { let java_value = (jcall!(countedLayerInterfaceFactory).getCountedPickedUpLayerInterfaceFactory()).clone(); java_value }.map(|reference| reference as Rc<RefCell<dyn PickedUpLayerInterfaceFactoryInterface>>);
                layerInterface = { let java_value = (jcall!(pickedUpLayerInterfaceFactoryInterface).getIconLayer()).clone(); java_value };
                y = 40 + (count * self.height);
                { let java_receiver = layerInterface.clone(); let java_arguments = (widthEdge.clone(), y.clone(), { let java_argument = jcall!(layerInterface).getZP(); java_argument },); jcall!(java_receiver).setPosition(java_arguments.0, java_arguments.1, java_arguments.2); };
                jcall!(layerInterface).paint(graphics.clone());
                jcall!(graphics).setColor(self.countedTotalStringColor.clone());
                jcall!(countedLayerInterfaceFactory).paint(graphics.clone());
                charArray = { let java_value = (jcall!(countedLayerInterfaceFactory).getTotalString()).clone(); java_value };
                { let java_receiver = graphics.clone(); let java_arguments = (charArray.clone(), 0, (charArray.len() as i32).clone(), widthEdge - jcall!(countedLayerInterfaceFactory).getXOffset(), y.clone(), 0,); jcall!(java_receiver).drawChars(java_arguments.0, java_arguments.1, java_arguments.2, java_arguments.3, java_arguments.4, java_arguments.5); };
                count += 1;
            }
        }
        if count > 0 {
            jcall!(graphics).setColor(self.countedPartsBorder.clone());
            jcall!(graphics).drawRect(lastWidth - (unsafe { CountedLayersHudPaintable_XXStringWidth.clone() } + self.dropSize), 40, unsafe { CountedLayersHudPaintable_XXStringWidth.clone() } + self.dropSize, (count * self.height) + 3);
        }
    }
    

    pub fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " CountedLayersHudPaintable ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            displayInfoSingleton: None,
            partInterfaceArray: Vec::new(),
            countedTotalStringColor: 0,
            countedPartsBorder: 0,
            startIndex: 0,
            dropSize: 0,
            myFontProcessor: None,
            height: 0,
        }
    }
}

