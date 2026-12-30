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
// package org.allbinary.input.motion.button
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::animation::Animation::Animation;
use crate::org::allbinary::animation::FeaturedAnimationInterfaceFactoryInterfaceFactory::FeaturedAnimationInterfaceFactoryInterfaceFactory;
use crate::org::allbinary::graphics::CellPosition::CellPosition;
use crate::org::allbinary::graphics::GPoint::GPoint;
use crate::org::allbinary::graphics::PointFactory::PointFactory;
use crate::org::allbinary::graphics::Rectangle::Rectangle;
use crate::org::allbinary::graphics::RectangleFactory::RectangleFactory;
use crate::org::allbinary::graphics::paint::Paintable::Paintable;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::TouchButtonInput::TouchButtonInput;
use super::TouchButtonResource::TouchButtonResource;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TouchButton {
    pub base: Paintable,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub touchButtonInput: Option<Rc<RefCell<TouchButtonInput>>>,
    pub animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>,
    pub hintAnimationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>,
    pub rawRectangle: Option<Rc<RefCell<Rectangle>>>,
    pub xBorder: i32,
    pub yBorder: i32,
    pub rectangleP: Option<Rc<RefCell<Rectangle>>>,
    pub cellPositionP: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>,
    pub animationX: i32,
    pub animationY: i32,
    pub hintAnimationY: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TouchButton
impl crate::java::lang::JavaCycles::JavaTrace for TouchButton {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.touchButtonInput, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.animationInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.hintAnimationInterface, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.rawRectangle, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.rectangleP, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.cellPositionP, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.touchButtonInput);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.animationInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.hintAnimationInterface);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.rawRectangle);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.rectangleP);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.cellPositionP);
    }
}


impl TouchButton {
    

    // throws Exception
    pub fn createButton(mut touchButtonInput: Option<Rc<RefCell<TouchButtonInput>>>, mut touchButtonResource: Option<Rc<RefCell<dyn crate::org::allbinary::input::motion::button::TouchButtonResource::TouchButtonResourceDyn>>>, mut rawRectangle: Option<Rc<RefCell<Rectangle>>>, mut cellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>, mut xBorder: i32, mut yBorder: i32) -> Option<Rc<RefCell<dyn TouchButtonDyn>>> {
        return TouchButton::new(touchButtonInput.clone(), { let java_argument = jcall!({ let receiver = jcall!(FeaturedAnimationInterfaceFactoryInterfaceFactory::getInstance()).get(({ let java_field = jcall!(touchButtonResource).as_TouchButtonResource_mut().RESOURCE.clone(); java_field }).clone()); receiver }).getInstance(0); java_argument }, { let java_argument = jcall!({ let receiver = jcall!(FeaturedAnimationInterfaceFactoryInterfaceFactory::getInstance()).get(({ let java_field = jcall!(touchButtonResource).as_TouchButtonResource_mut().HINT.clone(); java_field }).clone()); receiver }).getInstance(0); java_argument }, rawRectangle.clone(), cellPosition.clone(), xBorder.clone(), yBorder.clone()).map(|reference| reference as Rc<RefCell<dyn TouchButtonDyn>>);
    }
    

    pub fn new_struct(mut touchButtonInput: Option<Rc<RefCell<TouchButtonInput>>>, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut hintAnimationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut rawRectangle: Option<Rc<RefCell<Rectangle>>>, mut cellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>, mut xBorder: i32, mut yBorder: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(touchButtonInput, animationInterface, hintAnimationInterface, rawRectangle, cellPosition, xBorder, yBorder);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut touchButtonInput: Option<Rc<RefCell<TouchButtonInput>>>, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut hintAnimationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut rawRectangle: Option<Rc<RefCell<Rectangle>>>, mut cellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>, mut xBorder: i32, mut yBorder: i32) {
        let this: &mut Self = self;
    this.base = Paintable::new_struct();
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.rectangleP = crate::org::allbinary::graphics::RectangleFactory::RectangleFactory_SINGLETON.with(Clone::clone).clone();
        this.touchButtonInput = touchButtonInput.clone();
        this.animationInterface = animationInterface.clone();
        this.hintAnimationInterface = hintAnimationInterface.clone();
        this.rawRectangle = rawRectangle.clone();
        this.cellPositionP = cellPosition.clone();
        this.xBorder = xBorder.clone();
        this.yBorder = yBorder.clone();
        { let java_arguments = (); crate::org::allbinary::input::motion::button::TouchButton::TouchButtonDyn::updateRectangle(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::input::motion::button::TouchButton::TouchButtonDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) };
        { let java_receiver = this.logUtil.clone(); let java_arguments = ({ let java_argument = jcall!(StringMaker::new()).append(String::from("Created: ")).append({ let java_argument = { let java_arguments = (); <dyn crate::org::allbinary::input::motion::button::TouchButton::TouchButtonDyn>::toString(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::input::motion::button::TouchButton::TouchButtonDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) }; java_argument }).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
    }

    pub fn new(mut touchButtonInput: Option<Rc<RefCell<TouchButtonInput>>>, mut animationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut hintAnimationInterface: Option<Rc<RefCell<dyn crate::org::allbinary::animation::Animation::AnimationDyn>>>, mut rawRectangle: Option<Rc<RefCell<Rectangle>>>, mut cellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>>, mut xBorder: i32, mut yBorder: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(touchButtonInput, animationInterface, hintAnimationInterface, rawRectangle, cellPosition, xBorder, yBorder);
        this
    }
    

    pub fn paintHint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        jcall!(self.hintAnimationInterface).paintXY(graphics.clone(), self.animationX.clone(), self.hintAnimationY.clone());
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        jcall!(self.animationInterface).paintXY(graphics.clone(), self.animationX.clone(), self.animationY.clone());
    }
    

    pub fn updateRectangle(&mut self) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut pointFactory: Option<Rc<RefCell<PointFactory>>> = PointFactory::getInstance();
            let mut x: i32 = ({ let java_value = jcall!(self.rawRectangle).getWidth(); java_value }) * jcall!(self.cellPositionP).getColumn();
            let mut y: i32 = ({ let java_value = jcall!(self.rawRectangle).getHeight(); java_value }) * jcall!(self.cellPositionP).getRow();
            self.rectangleP = { let java_value = (Rectangle::new({ let java_argument = jcall!(pointFactory).createXY(x + self.xBorder, y + self.yBorder); java_argument }, { let java_argument = jcall!(self.rawRectangle).getWidth(); java_argument }, { let java_argument = jcall!(self.rawRectangle).getHeight(); java_argument })).clone(); java_value };
            let mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = jcall!(self.rectangleP).getPoint();
            self.animationX = { let java_value = (jcall!(point).getX()).clone(); java_value };
            self.animationY = { let java_value = (jcall!(point).getY()).clone(); java_value };
            self.hintAnimationY = self.animationY - 32;
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("updateRectangle"), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn getCellPosition(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>> {
        return self.cellPositionP.clone();
    }
    

    pub fn getRectangle(&mut self) -> Option<Rc<RefCell<Rectangle>>> {
        return self.rectangleP.clone();
    }
    

    pub fn getTouchButtonInput(&mut self) -> Option<Rc<RefCell<TouchButtonInput>>> {
        return self.touchButtonInput.clone();
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut stringUtil: Option<Rc<RefCell<StringUtil>>> = StringUtil::getInstance();
        jcall!(stringBuffer).append(String::from("TouchButton: "));
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_receiver = stringUtil.clone(); let java_arguments = ({ let java_argument = crate::java::lang::JavaSelf::java_box_reference({ let java_arguments = (); crate::org::allbinary::input::motion::button::TouchButton::TouchButtonDyn::getRectangle(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::input::motion::button::TouchButton::TouchButtonDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }); java_argument },); let java_result = jcall!(java_receiver).toString(java_arguments.0); java_result }; java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        jcall!(stringBuffer).append(String::from(" CellPosition: "));
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(self.cellPositionP.clone())); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        jcall!(stringBuffer).append(String::from(" xBorder: "));
        jcall!(stringBuffer).appendint(self.xBorder.clone());
        jcall!(stringBuffer).append(String::from(" yBorder: "));
        jcall!(stringBuffer).appendint(self.yBorder.clone());
        return jcall!(stringBuffer).toString();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " TouchButton Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::input::motion::button::TouchButton::TouchButtonDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::input::motion::button::TouchButton::TouchButtonDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " TouchButton Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Paintable::default_struct(),
            logUtil: None,
            commonStrings: None,
            touchButtonInput: None,
            animationInterface: None,
            hintAnimationInterface: None,
            rawRectangle: None,
            xBorder: 0,
            yBorder: 0,
            rectangleP: None,
            cellPositionP: None,
            animationX: 0,
            animationY: 0,
            hintAnimationY: 0,
        }
    }
}
impl std::ops::Deref for TouchButton {
    type Target = Paintable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for TouchButton {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait TouchButtonDyn: crate::org::allbinary::graphics::paint::Paintable::PaintableDyn {
    fn as_TouchButton(&self) -> &TouchButton;
    fn as_TouchButton_mut(&mut self) -> &mut TouchButton;
    fn paintHint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { TouchButton::paintHint(self.as_TouchButton_mut(), graphics) }
    fn updateRectangle(&mut self) { TouchButton::updateRectangle(self.as_TouchButton_mut()) }
    fn getCellPosition(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::CellPosition::CellPositionDyn>>> { TouchButton::getCellPosition(self.as_TouchButton_mut()) }
    fn getRectangle(&mut self) -> Option<Rc<RefCell<Rectangle>>> { TouchButton::getRectangle(self.as_TouchButton_mut()) }
    fn getTouchButtonInput(&mut self) -> Option<Rc<RefCell<TouchButtonInput>>> { TouchButton::getTouchButtonInput(self.as_TouchButton_mut()) }
}
impl TouchButtonDyn for TouchButton {
    fn as_TouchButton(&self) -> &TouchButton { self }
    fn as_TouchButton_mut(&mut self) -> &mut TouchButton { self }
}

impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for TouchButton {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for TouchButton {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::paint::Paintable::Paintable::paintThreed(crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::as_Paintable_mut(self), p1) }
}


