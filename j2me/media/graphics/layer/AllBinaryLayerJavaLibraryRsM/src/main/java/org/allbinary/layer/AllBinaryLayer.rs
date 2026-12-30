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
// package org.allbinary.layer
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::game::identification::BasicGroupFactory::BasicGroupFactory;
use crate::org::allbinary::game::identification::Group::Group;
use crate::org::allbinary::graphics::GPoint::GPoint;
use crate::org::allbinary::graphics::Rectangle::Rectangle;
use crate::org::allbinary::graphics::RectangleFactory::RectangleFactory;
use crate::org::allbinary::graphics::opengles::OpenGLFeatureUtil::OpenGLFeatureUtil;
use crate::org::allbinary::TsUtil::TsUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::math::PositionStrings::PositionStrings;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::org::allbinary::view::ViewPositionBase::ViewPositionBase;
use crate::org::allbinary::view::event::ViewPositionEvent::ViewPositionEvent;
use crate::java::lang::Exception::*;
use super::Layer::Layer;
use super::LayerInterface::LayerInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

fn java_string_hash(text: &str) -> i32 {
    text.chars().fold(0i32, |hash, character| hash.wrapping_mul(31).wrapping_add(character as i32))
}

pub struct AllBinaryLayer {
    pub base: Layer,
    pub viewPositionEvent: Option<Rc<RefCell<ViewPositionEvent>>>,
    pub halfWidth: i32,
    pub halfHeight: i32,
    pub name: String,
    pub viewPosition: Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of AllBinaryLayer
impl crate::java::lang::JavaCycles::JavaTrace for AllBinaryLayer {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.viewPositionEvent, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.viewPosition, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.viewPositionEvent);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.viewPosition);
    }
}

pub static AllBinaryLayer_NULL_ALLBINARY_LAYER: crate::JavaStatic<Option<Rc<RefCell<dyn AllBinaryLayerDyn>>>> = crate::JavaStatic::new(|| AllBinaryLayer::new({ let java_argument = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone(); java_argument }, crate::org::allbinary::graphics::RectangleFactory::RectangleFactory_SINGLETON.with(Clone::clone).clone(), crate::org::allbinary::view::ViewPositionBase::ViewPositionBase_NULL_VIEW_POSITION.with(Clone::clone).clone()).map(|reference| reference as Rc<RefCell<dyn AllBinaryLayerDyn>>));
pub static AllBinaryLayer_TYPE: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from("Type: "));
impl LayerInterface for AllBinaryLayer {
    fn getHeight(&mut self) -> i32 { Self::getHeight(self) }
    fn getWidth(&mut self) -> i32 { Self::getWidth(self) }
    fn getHalfHeight(&mut self) -> i32 { Self::getHalfHeight(self) }
    fn getHalfWidth(&mut self) -> i32 { Self::getHalfWidth(self) }
    fn getXP(&mut self) -> i32 { Self::getXP(self) }
    fn getYP(&mut self) -> i32 { Self::getYP(self) }
    fn getZP(&mut self) -> i32 { Self::getZP(self) }
    fn getX2(&mut self) -> i32 { Self::getX2(self) }
    fn getY2(&mut self) -> i32 { Self::getY2(self) }
    fn getZ2(&mut self) -> i32 { Self::getZ2(self) }
    fn isVisible(&mut self) -> bool { Self::isVisible(self) }
    fn moveDXYZ(&mut self, mut dx: i32, mut dy: i32, mut dz: i32) { Self::moveDXYZ(self, dx, dy, dz) }
    fn setVisible(&mut self, mut visible: bool) { Self::setVisible(self, visible) }
    fn implmentsTickableInterface(&mut self) -> bool { Self::implmentsTickableInterface(self) }
    fn implmentsCollidableInterface(&mut self) -> bool { Self::implmentsCollidableInterface(self) }
    fn implmentsGameInputInterface(&mut self) -> bool { Self::implmentsGameInputInterface(self) }
    fn implmentsArtificialIntelligenceCompositeInterface(&mut self) -> bool { Self::implmentsArtificialIntelligenceCompositeInterface(self) }
    fn getType(&mut self) -> i32 { Self::getType(self) }
}
impl crate::org::allbinary::layer::NamedInterface::NamedInterface for AllBinaryLayer {
    fn getName(&mut self) -> String { Self::getName(self) }
}
impl crate::org::allbinary::layer::PositionInterface::PositionInterface for AllBinaryLayer {
    fn setPosition(&mut self, mut x: i32, mut y: i32, mut z: i32) { Self::setPosition(self, x, y, z) }
}
impl crate::org::allbinary::game::identification::GroupInterfaceCompositeInterface::GroupInterfaceCompositeInterface for AllBinaryLayer {
    fn getGroupInterface(&mut self) -> Vec<Option<Rc<RefCell<Group>>>> { Self::getGroupInterface(self) }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for AllBinaryLayer {
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paintThreed(self, graphics) }
}

impl AllBinaryLayer {
    // A part can ask its enclosing layer for the view while the layer is painting.
    pub fn with_paint_views<R>(f: impl FnOnce(&RefCell<Vec<(usize, [i32; 5], Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>>)>>) -> R) -> R {
        thread_local! { static VIEWS: RefCell<Vec<(usize, [i32; 5], Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>>)>> = RefCell::new(Vec::new()); }
        VIEWS.with(f)
    }

    pub fn paint_layer(layer: Option<Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>>, graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        if let Some(owner) = crate::java::lang::JavaSelf::java_interface_cast::<dyn AllBinaryLayerDyn, _>(&layer) {
            let (view, coordinates) = { let mut value = owner.borrow_mut(); (value.getViewPosition(), [value.getXP(), value.getYP(), value.getZP(), value.getWidth(), value.getHeight()]) };
            Self::paint_parts(owner.as_ptr() as *const () as usize, coordinates, view, || jcall!(layer).paint(graphics));
        } else { jcall!(layer).paint(graphics); }
    }
    pub fn paint_parts<R>(address: usize, coordinates: [i32; 5], view: Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>>, paint: impl FnOnce() -> R) -> R {
        struct Restore;
        impl Drop for Restore { fn drop(&mut self) { AllBinaryLayer::with_paint_views(|views| { views.borrow_mut().pop(); }); } }
        Self::with_paint_views(|views| views.borrow_mut().push((address, coordinates, view)));
        let _restore = Restore;
        paint()
    }

    pub fn paint_coordinate(owner: &Option<Rc<RefCell<dyn AllBinaryLayerDyn>>>, axis: usize) -> Option<i32> {
        let address = owner.as_ref()?.as_ptr() as *const () as usize;
        Self::with_paint_views(|views| views.borrow().iter().rev().find(|(key,_,_)| *key == address).map(|(_,coordinates,_)| coordinates[axis]))
    }
    pub fn part_view(owner: Option<Rc<RefCell<dyn AllBinaryLayerDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>> {
        let owner = owner.expect("null owner");
        let address = owner.as_ptr() as *const () as usize;
        Self::with_paint_views(|views| views.borrow().iter().rev().find(|(key,_,_)| *key == address).map(|(_,_,view)| view.clone()))
            .unwrap_or_else(|| owner.borrow_mut().getViewPosition())
    }

    

    pub fn new_struct(mut name: String, mut rectangle: Option<Rc<RefCell<Rectangle>>>, mut viewPosition: Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(name, rectangle, viewPosition);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut name: String, mut rectangle: Option<Rc<RefCell<Rectangle>>>, mut viewPosition: Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>>) {
        let this: &mut Self = self;
    this.base.init_struct({ let java_argument = jcall!(rectangle).getWidth(); java_argument }, { let java_argument = jcall!(rectangle).getHeight(); java_argument });
        this.viewPositionEvent = ViewPositionEvent::new(crate::java_into_object(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))));
        this.viewPosition = crate::org::allbinary::view::ViewPositionBase::ViewPositionBase_NULL_VIEW_POSITION.with(Clone::clone).clone();
        // super(...) is in the struct literal above
        let mut localName: String = String::new();
        localName = { let java_value = (jcall!(StringMaker::new()).append(name.clone()).append(({ let java_field = jcall!(CommonSeps::getInstance()).COLON.clone(); java_field }).clone()).append({ let java_argument = format!("{:x}", ({ let java_argument = jcall!(TsUtil::getInstance()).hashCode(crate::java_into_object(String::from(std::any::type_name::<Self>()))); java_argument }) as i32); java_argument }).toString()).clone(); java_value };
        this.name = localName.clone();
        let mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> = jcall!(rectangle).getPoint();
        { let java_arguments = ({ let java_argument = jcall!(point).getX(); java_argument }, { let java_argument = jcall!(point).getY(); java_argument }, { let java_argument = jcall!(point).getZ(); java_argument },); crate::org::allbinary::layer::Layer::LayerDyn::setPosition(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0, java_arguments.1, java_arguments.2) };
        { let java_arguments = (({ let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) } >> 1).clone(),); crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::setHalfWidth(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        { let java_arguments = (({ let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) } >> 1).clone(),); crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::setHalfHeight(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        this.viewPosition = viewPosition.clone();
        jcall!(this.viewPosition).setAllbinaryLayer(crate::java::lang::JavaSelf::java_box_reference(crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*this))));
    }

    pub fn new(mut name: String, mut rectangle: Option<Rc<RefCell<Rectangle>>>, mut viewPosition: Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(name, rectangle, viewPosition);
        this
    }
    

    pub fn setPosition(&mut self, mut x: i32, mut y: i32, mut z: i32) {
        { let java_arguments = (x.clone(), y.clone(), z.clone(),); self.base.setPosition(java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn moveDXYZ(&mut self, mut dx: i32, mut dy: i32, mut dz: i32) {
        { let java_arguments = (dx.clone(), dy.clone(), dz.clone(),); self.base.moveDXYZ(java_arguments.0, java_arguments.1, java_arguments.2) };
    }
    

    pub fn getXP(&mut self) -> i32 {
        return self.base.getXP();
    }
    

    pub fn getYP(&mut self) -> i32 {
        return self.base.getYP();
    }
    

    pub fn getZP(&mut self) -> i32 {
        return self.base.getZP();
    }
    

    pub fn getWidth(&mut self) -> i32 {
        return self.base.getWidth();
    }
    

    pub fn getHeight(&mut self) -> i32 {
        return self.base.getHeight();
    }
    

    pub fn setVisible(&mut self, mut visible: bool) {
        { let java_arguments = (visible.clone(),); self.base.setVisible(java_arguments.0) };
    }
    

    pub fn isVisible(&mut self) -> bool {
        return self.base.isVisible();
    }
    

    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
        { let java_arguments = (graphics.clone(),); self.base.paint(java_arguments.0) };
    }
    

    // throws Exception
    pub fn onChangeEvent(&mut self, mut layerManagerEvent: Option<Rc<RefCell<ViewPositionEvent>>>) {
    }
    

    pub fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) {
    }
    

    // throws Exception
    pub fn release(&mut self) {
    }
    

    pub fn getX2(&mut self) -> i32 {
        return ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_value }) + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn getY2(&mut self) -> i32 {
        return ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_value }) + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
    }
    

    pub fn getZ2(&mut self) -> i32 {
        return (((({ let java_value = (({ let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getZP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }) as i64); java_value }) + { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getDepth(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) })) as i32);
    }
    

    pub fn getName(&mut self) -> String {
        return self.name.clone();
    }
    

    pub fn setHalfWidth(&mut self, mut halfWidth: i32) {
        self.halfWidth = halfWidth.clone();
    }
    

    pub fn getHalfWidth(&mut self) -> i32 {
        return self.halfWidth.clone();
    }
    

    pub fn setHalfHeight(&mut self, mut halfHeight: i32) {
        self.halfHeight = halfHeight.clone();
    }
    

    pub fn getHalfHeight(&mut self) -> i32 {
        return self.halfHeight.clone();
    }
    

    pub fn getHalfDepth(&mut self) -> i32 {
        return (({ let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getDepth(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }) as i32) / 2;
    }
    

    pub fn getViewPosition(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>> {
        return self.viewPosition.clone();
    }
    

    pub fn setViewPosition(&mut self, mut viewPosition: Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>>) {
        self.viewPosition = viewPosition.clone();
    }
    

    pub fn getGroupInterface(&mut self) -> Vec<Option<Rc<RefCell<Group>>>> {
        return ({ let java_field = jcall!(BasicGroupFactory::getInstance()).NONE_ARRAY.clone(); java_field }).clone();
    }
    

    pub fn implmentsTickableInterface(&mut self) -> bool {
        return false;
    }
    

    pub fn implmentsGameInputInterface(&mut self) -> bool {
        return false;
    }
    

    pub fn implmentsArtificialIntelligenceCompositeInterface(&mut self) -> bool {
        return false;
    }
    

    pub fn implmentsCollidableInterface(&mut self) -> bool {
        return false;
    }
    

    pub fn implementsThreedInterface(&mut self) -> bool {
        return jcall!(OpenGLFeatureUtil::getInstance()).isAnyThreed();
    }
    

    pub fn getType(&mut self) -> i32 {
        return -1;
    }
    

    pub fn getMultiPlayerType(&mut self) -> i32 {
        return -1;
    }
    

    pub fn toStringAppend(&mut self, mut stringBuffer: Option<Rc<RefCell<StringMaker>>>) {
        let mut commonSeps: Option<Rc<RefCell<CommonSeps>>> = CommonSeps::getInstance();
        let mut positionStrings: Option<Rc<RefCell<PositionStrings>>> = PositionStrings::getInstance();
        let mut commonLabels: Option<Rc<RefCell<CommonLabels>>> = CommonLabels::getInstance();
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::getName(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).COLON.clone(); java_field }).clone());
        jcall!(stringBuffer).append(AllBinaryLayer_TYPE.with(Clone::clone).clone());
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn::getType(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).appendint(java_arguments.0); };
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(positionStrings).X_LABEL.clone(); java_field }).clone());
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).appendint(java_arguments.0); };
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(positionStrings).Y_LABEL.clone(); java_field }).clone());
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).appendint(java_arguments.0); };
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(positionStrings).Z_LABEL.clone(); java_field }).clone());
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getZP(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).appendint(java_arguments.0); };
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonLabels).WIDTH_LABEL.clone(); java_field }).clone());
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).appendint(java_arguments.0); };
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonSeps).SPACE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(commonLabels).HEIGHT_LABEL.clone(); java_field }).clone());
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).appendint(java_arguments.0); };
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        { let java_arguments = (stringBuffer.clone(),); crate::org::allbinary::layer::Layer::LayerDyn::toStringAppend(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        return jcall!(stringBuffer).toString();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn LayerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn LayerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::PositionInterface::PositionInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::PositionInterface::PositionInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::identification::GroupInterfaceCompositeInterface::GroupInterfaceCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::identification::GroupInterfaceCompositeInterface::GroupInterfaceCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::LayerInterface::LayerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryLayer Layer ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::Layer::LayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " AllBinaryLayer Layer ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::Layer::LayerDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Layer::default_struct(),
            viewPositionEvent: None,
            halfWidth: 0,
            halfHeight: 0,
            name: String::new(),
            viewPosition: None,
        }
    }
}
impl std::ops::Deref for AllBinaryLayer {
    type Target = Layer;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AllBinaryLayer {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait AllBinaryLayerDyn: crate::org::allbinary::layer::Layer::LayerDyn {
    fn as_AllBinaryLayer(&self) -> &AllBinaryLayer;
    fn as_AllBinaryLayer_mut(&mut self) -> &mut AllBinaryLayer;
    fn onChangeEvent(&mut self, mut layerManagerEvent: Option<Rc<RefCell<ViewPositionEvent>>>) { AllBinaryLayer::onChangeEvent(self.as_AllBinaryLayer_mut(), layerManagerEvent) }
    fn paintThreed(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { AllBinaryLayer::paintThreed(self.as_AllBinaryLayer_mut(), graphics) }
    fn release(&mut self) { AllBinaryLayer::release(self.as_AllBinaryLayer_mut()) }
    fn getX2(&mut self) -> i32 { AllBinaryLayer::getX2(self.as_AllBinaryLayer_mut()) }
    fn getY2(&mut self) -> i32 { AllBinaryLayer::getY2(self.as_AllBinaryLayer_mut()) }
    fn getZ2(&mut self) -> i32 { AllBinaryLayer::getZ2(self.as_AllBinaryLayer_mut()) }
    fn getName(&mut self) -> String { AllBinaryLayer::getName(self.as_AllBinaryLayer_mut()) }
    fn setHalfWidth(&mut self, mut halfWidth: i32) { AllBinaryLayer::setHalfWidth(self.as_AllBinaryLayer_mut(), halfWidth) }
    fn getHalfWidth(&mut self) -> i32 { AllBinaryLayer::getHalfWidth(self.as_AllBinaryLayer_mut()) }
    fn setHalfHeight(&mut self, mut halfHeight: i32) { AllBinaryLayer::setHalfHeight(self.as_AllBinaryLayer_mut(), halfHeight) }
    fn getHalfHeight(&mut self) -> i32 { AllBinaryLayer::getHalfHeight(self.as_AllBinaryLayer_mut()) }
    fn getHalfDepth(&mut self) -> i32 { AllBinaryLayer::getHalfDepth(self.as_AllBinaryLayer_mut()) }
    fn getViewPosition(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>> { AllBinaryLayer::getViewPosition(self.as_AllBinaryLayer_mut()) }
    fn setViewPosition(&mut self, mut viewPosition: Option<Rc<RefCell<dyn crate::org::allbinary::view::ViewPositionBase::ViewPositionBaseDyn>>>) { AllBinaryLayer::setViewPosition(self.as_AllBinaryLayer_mut(), viewPosition) }
    fn getGroupInterface(&mut self) -> Vec<Option<Rc<RefCell<Group>>>> { AllBinaryLayer::getGroupInterface(self.as_AllBinaryLayer_mut()) }
    fn implmentsTickableInterface(&mut self) -> bool { AllBinaryLayer::implmentsTickableInterface(self.as_AllBinaryLayer_mut()) }
    fn implmentsGameInputInterface(&mut self) -> bool { AllBinaryLayer::implmentsGameInputInterface(self.as_AllBinaryLayer_mut()) }
    fn implmentsArtificialIntelligenceCompositeInterface(&mut self) -> bool { AllBinaryLayer::implmentsArtificialIntelligenceCompositeInterface(self.as_AllBinaryLayer_mut()) }
    fn implmentsCollidableInterface(&mut self) -> bool { AllBinaryLayer::implmentsCollidableInterface(self.as_AllBinaryLayer_mut()) }
    fn implementsThreedInterface(&mut self) -> bool { AllBinaryLayer::implementsThreedInterface(self.as_AllBinaryLayer_mut()) }
    fn getType(&mut self) -> i32 { AllBinaryLayer::getType(self.as_AllBinaryLayer_mut()) }
    fn getMultiPlayerType(&mut self) -> i32 { AllBinaryLayer::getMultiPlayerType(self.as_AllBinaryLayer_mut()) }
    fn toString(&mut self) -> String { AllBinaryLayer::toString(self.as_AllBinaryLayer_mut()) }
}
impl AllBinaryLayerDyn for AllBinaryLayer {
    fn as_AllBinaryLayer(&self) -> &AllBinaryLayer { self }
    fn as_AllBinaryLayer_mut(&mut self) -> &mut AllBinaryLayer { self }
}

impl crate::org::allbinary::layer::Layer::LayerDyn for AllBinaryLayer {
    fn as_Layer(&self) -> &crate::org::allbinary::layer::Layer::Layer { &self.base }
    fn as_Layer_mut(&mut self) -> &mut crate::org::allbinary::layer::Layer::Layer { &mut self.base }
    fn setPosition(&mut self, mut x: i32, mut y: i32, mut z: i32) { Self::setPosition(self, x, y, z) }
    fn moveDXYZ(&mut self, mut dx: i32, mut dy: i32, mut dz: i32) { Self::moveDXYZ(self, dx, dy, dz) }
    fn getXP(&mut self) -> i32 { Self::getXP(self) }
    fn getYP(&mut self) -> i32 { Self::getYP(self) }
    fn getZP(&mut self) -> i32 { Self::getZP(self) }
    fn getWidth(&mut self) -> i32 { Self::getWidth(self) }
    fn getHeight(&mut self) -> i32 { Self::getHeight(self) }
    fn setVisible(&mut self, mut visible: bool) { Self::setVisible(self, visible) }
    fn isVisible(&mut self) -> bool { Self::isVisible(self) }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { Self::paint(self, graphics) }
    fn toStringAppend(&mut self, mut stringBuffer: Option<Rc<RefCell<StringMaker>>>) { Self::toStringAppend(self, stringBuffer) }
}


